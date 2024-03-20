mod models;

use models::{Details, Host};
use tide::prelude::*;
use tide::{Request, Response};
use tide_tracing::TraceMiddleware;

async fn status(req: Request<()>) -> tide::Result {
    let hostname = match req.host() {
        Some(host) => host.to_string(),
        None => return Ok(Response::new(400)),
    };

    let response = Host {
        online: true,
        latency: "10ms".into(),
        host: hostname,
        details: Details {
            name: "".into(),
            description: "".into(),
        },
    };

    Ok(json!(response).into())
}

#[async_std::main]
async fn main() -> tide::Result<()> {
    let mut app = tide::new();
    let sub = tracing_subscriber::fmt();

    sub.with_max_level(tracing::Level::INFO).init();
    app.with(TraceMiddleware::new());

    app.at("/").get(status);
    app.listen("127.0.0.1:8080").await?;

    Ok(())
}
