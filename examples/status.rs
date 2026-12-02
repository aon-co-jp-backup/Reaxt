//! 成功ステータス(201/204)を返すConnectメソッドの実HTTP確認用。
//! `cargo run --example status -- 127.0.0.1:8099` のあと curl で POST する。
use reaxt::backend::Module;
use reaxt::app::App;
use std::sync::Arc;

fn main() {
    let addr = std::env::args().nth(1).unwrap_or_else(|| "127.0.0.1:8099".into());
    let app = App::new("status")
        .module(
            Module::new()
                .method_status("demo.Item", "Create", |_, b| Ok((201, format!("{{\"created\":{b}}}"))))
                .method_status("demo.Item", "Delete", |_, _| Ok((204, String::new())))
                .method("demo.Item", "Get", |_, _| Ok("{\"ok\":true}".into())),
        )
        .finish();
    let l = std::net::TcpListener::bind(&addr).expect("bind");
    reaxt::server::serve(Arc::new(app), l);
}
