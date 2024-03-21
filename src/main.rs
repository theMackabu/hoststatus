mod config;
mod models;

use fastping_rs::PingResult::{Idle, Receive};
use fastping_rs::Pinger;

use tide::prelude::*;
use tide::{Request, Response};
use tide_tracing::TraceMiddleware;

fn error(code: u16, message: &str) -> tide::Result {
    let error = json!({"error": message});
    Ok(Response::builder(code).body(error).build())
}

async fn status(req: Request<models::Config>) -> tide::Result {
    let hostname = match req.host() {
        Some(host) => host.to_string(),
        None => return error(400, "hostname not found"),
    };

    let (pinger, results) = match Pinger::new(None, Some(56)) {
        Ok((pinger, results)) => (pinger, results),
        Err(_) => return error(500, "ping failed"),
    };

    pinger.add_ipaddr("8.8.8.8");
    pinger.ping_once();

    match results.recv() {
        Ok(result) => match result {
            Idle { addr } => {
                println!("Idle Address {}.", addr);
            }
            Receive { addr, rtt } => {
                println!("Receive from Address {} in {:?}.", addr, rtt);
            }
        },
        Err(_) => return error(500, "worker disconnected"),
    }

    let response = models::Response {
        online: true,
        latency: "10ms".into(),
        host: hostname,
        description: "".into(),
    };

    Ok(json!(response).into())
}

#[async_std::main]
async fn main() -> tide::Result<()> {
    let config = config::read();
    let sub = tracing_subscriber::fmt();
    let mut app = tide::with_state(config.clone());

    sub.with_max_level(tracing::Level::INFO).init();
    app.with(TraceMiddleware::new());

    app.at("/").get(status);
    app.listen(config.settings.listen).await?;

    Ok(())
}
