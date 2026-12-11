//! バックエンド層(Nest.js相当): DIコンテナ・ガード・モジュール・Connect単純呼び出し。
//!
//! API方針(REST全廃): メソッドは `POST /<パッケージ.Service>/<Method>`、本文はJSON(Connect unary)。
//! 本文のJSONの読み書きは呼び出し側(RJSONの`from_str_secure`等)に任せ、ここは文字列で受け渡す
//! (コアを依存ゼロに保つため)。上限は`MAX_BODY`で必ず掛ける。
use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::Arc;

pub const MAX_BODY: usize = 1 << 20;

/// DIコンテナ(型をキーにした共有インスタンス。Nestのprovider相当)。
#[derive(Default, Clone)]
pub struct Container(HashMap<TypeId, Arc<dyn Any + Send + Sync>>);

impl Container {
    pub fn provide<T: Send + Sync + 'static>(&mut self, v: T) {
        self.0.insert(TypeId::of::<T>(), Arc::new(v));
    }
    pub fn get<T: Send + Sync + 'static>(&self) -> Option<Arc<T>> {
        self.0.get(&TypeId::of::<T>()).and_then(|a| a.clone().downcast::<T>().ok())
    }
}

/// ハンドラ/ガードに渡す文脈。
pub struct Ctx<'a> {
    pub container: &'a Container,
    pub headers: &'a [(String, String)],
}

impl Ctx<'_> {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }
    pub fn get<T: Send + Sync + 'static>(&self) -> Option<Arc<T>> {
        self.container.get::<T>()
    }
}

/// 失敗(HTTPステータス+メッセージ)。Connectのエラーコードへ対応づく。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Denied {
    pub status: u16,
    pub message: String,
}

impl Denied {
    pub fn new(status: u16, message: impl Into<String>) -> Self {
        Denied { status, message: message.into() }
    }
}

pub type Guard = Arc<dyn Fn(&Ctx) -> Result<(), Denied> + Send + Sync>;
pub type MethodFn = Arc<dyn Fn(&Ctx, &str) -> Result<String, Denied> + Send + Sync>;

/// 成功時のステータスも返せるメソッド(200以外の2xx、例 201)。
pub type StatusMethodFn = Arc<dyn Fn(&Ctx, &str) -> Result<(u16, String), Denied> + Send + Sync>;

/// 応答ヘッダー・3xxリダイレクトも返せるメソッドの結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: String,
    /// 許可リストにある Content-Type(`content_type("html")` 等)。未指定は application/json。
    pub content_type: Option<&'static str>,
}

/// `res.type(..)` 相当の許可リスト(種別名または完全なMIME)から Content-Type を引く。
pub fn content_type_for(kind: &str) -> Option<&'static str> {
    Some(match kind.to_ascii_lowercase().split(';').next().unwrap_or("").trim() {
        "json" | "application/json" => "application/json; charset=utf-8",
        "html" | "text/html" => "text/html; charset=utf-8",
        "text" | "txt" | "text/plain" => "text/plain; charset=utf-8",
        "xml" | "application/xml" | "text/xml" => "application/xml; charset=utf-8",
        "css" | "text/css" => "text/css; charset=utf-8",
        "js" | "javascript" | "text/javascript" => "text/javascript; charset=utf-8",
        "csv" | "text/csv" => "text/csv; charset=utf-8",
        _ => return None,
    })
}

/// `encodeURIComponent` 相当(英数字と `-_.!~*'()` 以外を%エンコード)。リダイレクト先への値の埋め込みに使う。
pub fn encode_uri_component(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
            o.push(b as char);
        } else {
            o.push_str(&format!("%{b:02X}"));
        }
    }
    o
}

impl Reply {
    pub fn new(status: u16, body: impl Into<String>) -> Self {
        Reply { status, headers: Vec::new(), body: body.into(), content_type: None }
    }
    /// 許可リスト外の種別は不正な応答として500にする。
    pub fn content_type(mut self, kind: &str) -> Self {
        match content_type_for(kind) {
            Some(c) => self.content_type = Some(c),
            None => self.headers.push(("content-type".into(), kind.into())),
        }
        self
    }
    /// 301/302/303/307/308 と `Location`。本文は空。
    pub fn redirect(status: u16, location: impl Into<String>) -> Self {
        Reply { status, headers: vec![("location".into(), location.into())], body: String::new(), content_type: None }
    }
    pub fn header(mut self, k: impl Into<String>, v: impl Into<String>) -> Self {
        self.headers.push((k.into(), v.into()));
        self
    }
}

pub type ReplyMethodFn = Arc<dyn Fn(&Ctx, &str) -> Result<Reply, Denied> + Send + Sync>;

/// 検証して整える。2xx、またはLocation付きの301/302/303/307/308だけ通す。
/// ヘッダーに改行・不正名、ホスト管理の見出し(content-length等)が含まれたら500にする。
fn finalize(r: Reply) -> (u16, Vec<(String, String)>, String) {
    let bad = |m: &str| {
        let (st, j) = err_json(&Denied::new(500, m));
        (st, Vec::new(), j)
    };
    for (k, v) in &r.headers {
        let ok_name = !k.is_empty() && k.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b));
        if !ok_name || v.contains(['\r', '\n', '\0']) {
            return bad("handler returned an invalid response header");
        }
        let l = k.to_ascii_lowercase();
        if ["content-length", "transfer-encoding", "connection", "content-type"].contains(&l.as_str()) {
            return bad("handler set a host-managed response header");
        }
    }
    let mut r = r;
    if let Some(ct) = r.content_type {
        r.headers.push(("content-type".into(), ct.into()));
    }
    match r.status {
        204 | 205 => (r.status, r.headers, String::new()),
        200..=299 => (r.status, r.headers, r.body),
        301 | 302 | 303 | 307 | 308 => {
            let loc = r.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case("location")).map(|(_, v)| v.as_str());
            match loc {
                Some(l) if !l.is_empty() => (r.status, r.headers, String::new()),
                _ => bad("redirect without Location"),
            }
        }
        _ => bad("handler returned a non-2xx success status"),
    }
}

struct Entry {
    handler: ReplyMethodFn,
    guards: Vec<Guard>,
}

/// Nestの`@Module`相当: provider・ガード・メソッドをまとめた単位。
#[derive(Default)]
pub struct Module {
    providers: Vec<Box<dyn FnOnce(&mut Container)>>,
    guards: Vec<Guard>,
    methods: Vec<(String, String, ReplyMethodFn)>,
}

impl Module {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn provide<T: Send + Sync + 'static>(mut self, v: T) -> Self {
        self.providers.push(Box::new(move |c| c.provide(v)));
        self
    }
    /// このモジュールのメソッド全てに掛かるガード(Nestの`@UseGuards`相当)。
    pub fn guard(mut self, g: impl Fn(&Ctx) -> Result<(), Denied> + Send + Sync + 'static) -> Self {
        self.guards.push(Arc::new(g));
        self
    }
    /// `service`は`pkg.Service`形式、`method`はメソッド名。
    pub fn method(
        mut self,
        service: &str,
        method: &str,
        f: impl Fn(&Ctx, &str) -> Result<String, Denied> + Send + Sync + 'static,
    ) -> Self {
        self.methods.push((service.into(), method.into(), Arc::new(move |c, b| f(c, b).map(|j| Reply::new(200, j)))));
        self
    }
    /// 成功時のステータスを選べるメソッド。`Ok((201, json))`のように2xx(200..=299)を返す。
    /// 範囲外は500に落とす(3xx/4xxを成功として返さない)。204/205は本文を空にする。
    pub fn method_status(
        mut self,
        service: &str,
        method: &str,
        f: impl Fn(&Ctx, &str) -> Result<(u16, String), Denied> + Send + Sync + 'static,
    ) -> Self {
        self.methods.push((service.into(), method.into(), Arc::new(move |c, b| f(c, b).map(|(st, j)| Reply::new(st, j)))));
        self
    }
    /// 成功ステータス・応答ヘッダー・3xxリダイレクト(`Reply::redirect`)を返せるメソッド。
    pub fn method_reply(
        mut self,
        service: &str,
        method: &str,
        f: impl Fn(&Ctx, &str) -> Result<Reply, Denied> + Send + Sync + 'static,
    ) -> Self {
        self.methods.push((service.into(), method.into(), Arc::new(f)));
        self
    }
}

#[derive(Default)]
pub struct Backend {
    container: Container,
    global_guards: Vec<Guard>,
    methods: HashMap<(String, String), Entry>,
}

impl Backend {
    pub fn register(&mut self, m: Module) {
        for p in m.providers {
            p(&mut self.container);
        }
        for (s, n, h) in m.methods {
            self.methods.insert((s, n), Entry { handler: h, guards: m.guards.clone() });
        }
    }
    pub fn global_guard(&mut self, g: impl Fn(&Ctx) -> Result<(), Denied> + Send + Sync + 'static) {
        self.global_guards.push(Arc::new(g));
    }
    pub fn container(&self) -> &Container {
        &self.container
    }
    /// 登録済みの `/<Service>/<Method>` 一覧(ホスト側のルート登録用)。
    pub fn paths(&self) -> Vec<String> {
        let mut v: Vec<String> = self.methods.keys().map(|(s, m)| format!("/{s}/{m}")).collect();
        v.sort();
        v
    }

    /// Connect単純呼び出し。該当メソッドが無ければ`None`(ページ側へ回す)。
    /// 戻り値は(ステータス, JSON本文)。応答ヘッダーが要るなら`call_full`。
    pub fn call(&self, http_method: &str, path: &str, headers: &[(String, String)], body: &str) -> Option<(u16, String)> {
        self.call_full(http_method, path, headers, body).map(|(st, _, b)| (st, b))
    }

    /// `call`に応答ヘッダーも付けた版。戻り値は(ステータス, 応答ヘッダー, 本文)。
    pub fn call_full(&self, http_method: &str, path: &str, headers: &[(String, String)], body: &str) -> Option<(u16, Vec<(String, String)>, String)> {
        let path = path.split(['?', '#']).next().unwrap_or("");
        let (svc, m) = path.strip_prefix('/')?.rsplit_once('/')?;
        let entry = self.methods.get(&(svc.to_string(), m.to_string()))?;
        let e = |d: Denied| {
            let (st, j) = err_json(&d);
            Some((st, Vec::new(), j))
        };
        if http_method != "POST" {
            return e(Denied::new(405, "POST only"));
        }
        if body.len() > MAX_BODY {
            return e(Denied::new(413, "body too large"));
        }
        let ctx = Ctx { container: &self.container, headers };
        for g in self.global_guards.iter().chain(entry.guards.iter()) {
            if let Err(d) = g(&ctx) {
                return e(d);
            }
        }
        match (entry.handler)(&ctx, body) {
            Ok(r) => Some(finalize(r)),
            Err(d) => e(d),
        }
    }
}

fn code(status: u16) -> &'static str {
    match status {
        400 => "invalid_argument",
        401 => "unauthenticated",
        403 => "permission_denied",
        404 => "not_found",
        405 | 413 => "failed_precondition",
        429 => "resource_exhausted",
        504 => "deadline_exceeded",
        // Connect's code <-> HTTP table: 408 / 409 / 499 / 501 / 502 / 503 have their own codes
        408 => "deadline_exceeded",
        409 => "aborted",
        499 => "canceled",
        501 => "unimplemented",
        502 | 503 => "unavailable",
        // any other 4xx has no Connect code of its own: "unknown" (not "internal", which means a server bug)
        400..=499 => "unknown",
        _ => "internal",
    }
}

#[cfg(test)]
mod code_tests {
    #[test]
    fn statuses_map_to_connect_codes() {
        for (s, c) in [(400, "invalid_argument"), (409, "aborted"), (410, "unknown"), (418, "unknown"), (422, "unknown"),
                       (500, "internal"), (501, "unimplemented"), (503, "unavailable"), (499, "canceled")] {
            assert_eq!(super::code(s), c, "{s}");
        }
    }
}

fn err_json(d: &Denied) -> (u16, String) {
    let mut msg = String::new();
    for c in d.message.chars() {
        match c {
            '"' => msg.push_str("\\\""),
            '\\' => msg.push_str("\\\\"),
            c if (c as u32) < 0x20 => msg.push(' '),
            c => msg.push(c),
        }
    }
    (d.status, format!("{{\"code\":\"{}\",\"message\":\"{}\"}}", code(d.status), msg))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Counter(std::sync::atomic::AtomicU32);

    fn backend() -> Backend {
        let mut b = Backend::default();
        b.register(
            Module::new()
                .provide(Counter(Default::default()))
                .guard(|c| match c.header("authorization") {
                    Some("Bearer ok") => Ok(()),
                    Some(_) => Err(Denied::new(403, "bad token")),
                    None => Err(Denied::new(401, "login required")),
                })
                .method("demo.v1.Counter", "Inc", |c, _| {
                    let n = c.get::<Counter>().ok_or(Denied::new(500, "no provider"))?;
                    Ok(format!("{{\"n\":{}}}", n.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1))
                }),
        );
        b
    }

    #[test]
    fn success_status_2xx() {
        let mut b = Backend::default();
        b.register(
            Module::new()
                .method_status("demo.Item", "Create", |_, _| Ok((201, "{\"id\":1}".into())))
                .method_status("demo.Item", "Del", |_, _| Ok((204, "x".into())))
                .method_status("demo.Item", "Bad", |_, _| Ok((302, "{}".into()))),
        );
        assert_eq!(b.call("POST", "/demo.Item/Create", &[], "{}"), Some((201, "{\"id\":1}".into())));
        assert_eq!(b.call("POST", "/demo.Item/Del", &[], "{}"), Some((204, String::new())));
        assert_eq!(b.call("POST", "/demo.Item/Bad", &[], "{}").unwrap().0, 500);
    }

    #[test]
    fn method_reply_redirect_and_headers() {
        let mut b = Backend::default();
        b.register(
            Module::new()
                .method_reply("demo.R", "Go", |_, _| Ok(Reply::redirect(302, "/next").header("set-cookie", "a=1; HttpOnly")))
                .method_reply("demo.R", "Made", |_, _| Ok(Reply::new(201, "{}").header("x-id", "7")))
                .method_reply("demo.R", "NoLoc", |_, _| Ok(Reply::new(302, "")))
                .method_reply("demo.R", "Inject", |_, _| Ok(Reply::new(200, "{}").header("x", "a\r\nset-cookie: evil=1")))
                .method_reply("demo.R", "Host", |_, _| Ok(Reply::new(200, "{}").header("Content-Length", "1")))
                .method_reply("demo.R", "Teapot", |_, _| Ok(Reply::new(418, "{}"))),
        );
        let go = b.call_full("POST", "/demo.R/Go", &[], "{}").unwrap();
        assert_eq!(go.0, 302);
        assert!(go.1.contains(&("location".into(), "/next".into())) && go.1.iter().any(|(k, _)| k == "set-cookie") && go.2.is_empty());
        let made = b.call_full("POST", "/demo.R/Made", &[], "{}").unwrap();
        assert_eq!((made.0, made.2.as_str()), (201, "{}"));
        assert!(made.1.contains(&("x-id".into(), "7".into())));
        for p in ["NoLoc", "Inject", "Host", "Teapot"] {
            let r = b.call_full("POST", &format!("/demo.R/{p}"), &[], "{}").unwrap();
            assert_eq!(r.0, 500, "{p}");
            assert!(r.1.is_empty());
        }
    }

    #[test]
    fn di_guard_and_errors() {
        let b = backend();
        let ok = [("Authorization".to_string(), "Bearer ok".to_string())];
        assert_eq!(b.call("POST", "/demo.v1.Counter/Inc", &ok, "{}"), Some((200, "{\"n\":1}".into())));
        assert_eq!(b.call("POST", "/demo.v1.Counter/Inc", &ok, "{}").unwrap().1, "{\"n\":2}");
        let r = b.call("POST", "/demo.v1.Counter/Inc", &[], "{}").unwrap();
        assert_eq!(r.0, 401);
        assert!(r.1.contains("unauthenticated"));
        let bad = [("authorization".to_string(), "Bearer x".to_string())];
        assert_eq!(b.call("POST", "/demo.v1.Counter/Inc", &bad, "").unwrap().0, 403);
        assert_eq!(b.call("GET", "/demo.v1.Counter/Inc", &ok, "").unwrap().0, 405);
        assert_eq!(b.call("POST", "/demo.v1.Counter/Inc", &ok, &"x".repeat(MAX_BODY + 1)).unwrap().0, 413);
        assert!(b.call("POST", "/demo.v1.Counter/Nope", &ok, "").is_none());
        assert!(b.call("POST", "/about", &ok, "").is_none());
        assert_eq!(b.paths(), vec!["/demo.v1.Counter/Inc"]);
    }
}
