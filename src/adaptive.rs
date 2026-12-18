//! Versionless page policy. Only application-owned, compiled assets are registered here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    RCss,
    Css3,
    RBootstrap,
    Bootstrap,
    RTypeScript,
    TypeScript,
    RJavaScript,
    JavaScript,
    Wasm,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Render {
    Static,
    HyperTokio,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Client {
    #[default]
    Auto,
    Html,
    Script,
    Wasm,
}
pub const LOADER: &str = include_str!("adaptive.mjs");
/// Tauri v2-shaped invoke helper; the host injects a transport and no Tauri runtime is used.
pub const TAURI_BRIDGE: &str = include_str!("tauri.mjs");
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Markup {
    #[default]
    Auto,
    Html,
    RHtml,
}
#[derive(Clone, Debug, Default)]
pub struct Page {
    pub markup: Markup,
    pub title: String,
    pub description: String,
    pub layout: String,
    pub private: bool,
    pub dynamic: bool,
    pub interactive: bool,
    /// Enable WASM selection only for measured high-frequency interactions.
    pub high_frequency: bool,
    pub offline: bool,
    pub client: Client,
    assets: Vec<(Source, String)>,
}
#[derive(Debug)]
pub struct Output {
    pub html: String,
    pub render: Render,
    pub client: Client,
    pub cache: &'static str,
}
impl Page {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            ..Self::default()
        }
    }
    /// A local JS module initializes WASM. Source TS, Rust and uncompiled CSS are never served.
    pub fn asset(mut self, source: Source, path: &str) -> Result<Self, &'static str> {
        use Source::*;
        let css = matches!(source, RCss | Css3 | RBootstrap | Bootstrap);
        if !path.starts_with('/')
            || path.contains("//")
            || path.contains("..")
            || !path
                .bytes()
                .all(|x| x.is_ascii_alphanumeric() || b"/-._".contains(&x))
            || !(if css {
                path.ends_with(".css")
            } else {
                path.ends_with(".js") || path.ends_with(".mjs")
            })
        {
            return Err("expected a compiled same-origin asset");
        }
        self.assets.retain(|(s, _)| *s != source);
        self.assets.push((source, path.into()));
        Ok(self)
    }
    fn pick(&self, order: &[Source]) -> Option<&str> {
        order.iter().find_map(|want| {
            self.assets
                .iter()
                .find(|(source, _)| source == want)
                .map(|(_, p)| p.as_str())
        })
    }
    /// Authorize before calling the trusted HTML renderer. Never pass raw user HTML.
    pub fn render(
        &self,
        allowed: bool,
        body: impl FnOnce() -> String,
    ) -> Result<Output, &'static str> {
        use Source::*;
        if self.private && !allowed {
            return Err("forbidden");
        }
        #[cfg(not(feature = "dom_bridge"))]
        if self.markup == Markup::RHtml {
            return Err("RHTML requires dom_bridge");
        }
        let html = body();
        #[cfg(feature = "dom_bridge")]
        let html = if self.markup == Markup::Html {
            html
        } else {
            rhtml5::parse_document(&html).to_html()
        };

        let dynamic = self.private || self.dynamic;
        let interactive = self.interactive
            || self.offline
            || self.high_frequency
            || [
                "data-rx-click=",
                "data-rx-input=",
                "data-rx-submit=",
                "data-rx-island=",
                "data-rx-frame=",
                "data-rx-high-frequency=",
                "data-interactive",
            ]
            .iter()
            .any(|s| html.contains(s));
        let js = self.pick(&[RTypeScript, TypeScript, RJavaScript, JavaScript]);
        let wasm = self.pick(&[Wasm]);
        let high_frequency = self.high_frequency
            || ["data-rx-frame=", "data-rx-high-frequency="]
                .iter()
                .any(|s| html.contains(s));
        let client = match self.client {
            Client::Html => Client::Html,
            Client::Auto if !interactive => Client::Html,
            Client::Auto if wasm.is_some() && (self.offline || high_frequency) => Client::Wasm,
            Client::Auto if js.is_some() => Client::Script,
            Client::Auto => Client::Html,
            Client::Wasm if wasm.is_none() => return Err("missing WASM module entry"),
            Client::Script if js.is_none() => return Err("missing JavaScript module entry"),
            other => other,
        };
        let esc = |s: &str| {
            s.replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
                .replace('"', "&quot;")
                .replace('\'', "&#39;")
        };
        let mut head=format!("<!doctype html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>{}</title><meta name=\"description\" content=\"{}\">",esc(&self.title),esc(&self.description));
        for css in [
            self.pick(&[RBootstrap, Bootstrap]),
            self.pick(&[RCss, Css3]),
        ]
        .into_iter()
        .flatten()
        {
            head.push_str(&format!("<link rel=\"stylesheet\" href=\"{css}\">"));
        }
        let script = match client {
            Client::Wasm => wasm,
            Client::Script => js,
            _ => None,
        };
        if client == Client::Wasm {
            let module = wasm.ok_or("missing WASM module entry")?;
            let fallback = js.unwrap_or_default();
            head.push_str(&format!(r#"<script type="module" src="/_adaptive/boot.mjs" data-adaptive-wasm="{module}" data-adaptive-js="{fallback}"></script>"#))
        } else if let Some(src) = script {
            head.push_str(&format!("<script type=\"module\" src=\"{src}\"></script>"))
        }
        Ok(Output {
            html: format!(
                "{head}</head><body data-layout=\"{}\">{html}</body></html>",
                esc(&self.layout)
            ),
            client,
            render: if dynamic {
                Render::HyperTokio
            } else {
                Render::Static
            },
            cache: if dynamic {
                "private, no-store"
            } else {
                "public, max-age=0, must-revalidate"
            },
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn markup_preference_is_explicit() {
        let mut p = Page::new("example");
        p.markup = Markup::Html;
        let body = || "<p class='a'>Hello</p>".to_owned();
        assert!(p.render(true, body).unwrap().html.contains("class='a'"));
        p.markup = Markup::RHtml;
        #[cfg(feature = "dom_bridge")]
        assert!(p.render(true, body).unwrap().html.contains("class=\"a\""));
        #[cfg(not(feature = "dom_bridge"))]
        assert!(p.render(true, body).is_err());
    }

    #[test]
    fn guard_and_metadata() {
        let mut p = Page::new("<secret>");
        p.private = true;
        assert_eq!(p.render(false, || panic!()).unwrap_err(), "forbidden");
        let output = p.render(true, || "<p>ok</p>".into()).unwrap();
        assert_eq!(output.cache, "private, no-store");
        assert_eq!(output.render, Render::HyperTokio);
        assert!(output.html.contains("&lt;secret&gt;") && !output.html.contains("<script"));
    }
    #[test]
    fn wasm_is_selected_only_for_high_frequency_or_offline_work() {
        let mut page = Page::new("interactive")
            .asset(Source::JavaScript, "/ui.js")
            .unwrap()
            .asset(Source::Wasm, "/ui-wasm.mjs")
            .unwrap();
        page.interactive = true;
        assert_eq!(
            page.render(true, String::new).unwrap().client,
            Client::Script
        );
        page.high_frequency = true;
        let output = page.render(true, String::new).unwrap();
        assert_eq!(output.client, Client::Wasm);
        assert!(output.html.contains("/_adaptive/boot.mjs"));
    }
    #[test]
    fn high_frequency_marker_selects_local_wasm() {
        let page = Page::new("chart")
            .asset(Source::Wasm, "/chart.mjs")
            .unwrap();
        let output = page
            .render(true, || "<div data-rx-frame=\"true\"></div>".into())
            .unwrap();
        assert_eq!(output.client, Client::Wasm);
    }
    #[test]
    fn bundles_and_fallback() {
        use Source::*;
        let mut page = Page::new("test")
            .asset(Css3, "/standard.css")
            .unwrap()
            .asset(RCss, "/style.css")
            .unwrap()
            .asset(Bootstrap, "/b.css")
            .unwrap()
            .asset(RBootstrap, "/rb.css")
            .unwrap()
            .asset(JavaScript, "/a.js")
            .unwrap()
            .asset(RJavaScript, "/r.js")
            .unwrap()
            .asset(TypeScript, "/t.js")
            .unwrap()
            .asset(RTypeScript, "/rt.js")
            .unwrap();
        let plain = page.render(false, String::new).unwrap();
        assert_eq!(plain.client, Client::Html);
        assert!(
            !plain.html.contains("<script")
                && plain.html.contains("/style.css")
                && plain.html.contains("/rb.css")
                && !plain.html.contains("/standard.css")
        );
        page.interactive = true;
        assert!(page
            .render(false, String::new)
            .unwrap()
            .html
            .contains("/rt.js"));
        page.offline = true;
        assert_eq!(
            page.render(false, String::new).unwrap().client,
            Client::Script
        );
        page = page.asset(Wasm, "/mount.mjs").unwrap();
        assert_eq!(
            page.render(false, String::new).unwrap().client,
            Client::Wasm
        );
        page.client = Client::Html;
        assert_eq!(
            page.render(false, String::new).unwrap().client,
            Client::Html
        );
        for path in ["//bad/a.js", "/unbuilt.ts", "/../a.js", "/x\".js"] {
            assert!(page.clone().asset(TypeScript, path).is_err())
        }
    }
}
