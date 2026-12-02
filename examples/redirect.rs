//! 3xxリダイレクトと応答ヘッダーを返すConnectメソッドの実HTTP確認用。
//! `cargo run --example redirect -- 127.0.0.1:8098` のあと `curl -i -X POST` で確認する。
use reaxt::app::App;
use reaxt::backend::{Module, Reply};
use std::sync::Arc;

fn main() {
    let addr = std::env::args().nth(1).unwrap_or_else(|| "127.0.0.1:8098".into());
    let app = App::new("redirect")
        .module(
            Module::new()
                .method_reply("demo.Nav", "Go", |_, _| Ok(Reply::redirect(302, "/next").header("set-cookie", "sid=1; HttpOnly").header("x-trace", "t1")))
                .method_reply("demo.Nav", "Made", |_, _| Ok(Reply::new(201, "{\"id\":7}").header("x-id", "7")))
                .method_reply("demo.Nav", "NoLoc", |_, _| Ok(Reply::new(302, "")))
                .method_reply("demo.Nav", "Inject", |_, _| Ok(Reply::new(200, "{}").header("x", "a\r\nset-cookie: evil=1"))),
        )
        .finish();
    let l = std::net::TcpListener::bind(&addr).expect("bind");
    reaxt::server::serve(Arc::new(app), l);
}
