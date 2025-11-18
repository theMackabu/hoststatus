mod config;
mod extras;
mod models;

use fastping_rs::PingResult::{Idle, Receive};
use fastping_rs::Pinger;

use extras::{error, get_ms};
use macros_rs::fmt::crashln;
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tide::Request;
use tide_tracing::TraceMiddleware;

async fn status(req: Request<models::AppState>) -> tide::Result {
    let hostname = match req.host() {
        Some(host) => host.to_string(),
        None => return error(400, "host header empty"),
    };

    let host = match req.state().config.hostnames.get(&hostname) {
        Some(host) => match host.enabled {
            true => host,
            false => return error(400, "host disabled"),
        },
        None => match hostname == req.state().config.settings.index {
            true => {
                let hosts = req.state().config.hostnames.clone();
                let map: BTreeMap<String, String> = hosts.iter().filter(|(_, host)| host.enabled).map(|(name, host)| (name.clone(), host.description.clone())).collect();
                return Ok(json!({"origin": req.state().config.settings.origin.to_string(), "hosts": map}).into());
            }
            false => return error(404, "host not found"),
        },
    };

    {
        let pinger = req.state().pinger.lock().unwrap();
        pinger.add_ipaddr(&host.ip);
        pinger.ping_once();
    }

    let rtt = {
        let results = req.state().results.lock().unwrap();
        match results.recv() {
            Ok(result) => match result {
                Idle { .. } => Duration::new(0, 0),
                Receive { rtt, .. } => rtt,
            },
            Err(_) => return error(500, "worker disconnected"),
        }
    };

    let status = match rtt.as_nanos() {
        0 => false,
        _ => true,
    };

    let response = models::Response {
        online: status,
        host: hostname,
        latency: get_ms(rtt),
        origin: req.state().config.settings.origin.to_string(),
        description: host.description.to_string(),
    };

    Ok(json!(response).into())
}

#[async_std::main]
async fn main() -> tide::Result<()> {
    let config = config::read();
    let sub = tracing_subscriber::fmt();

    let (pinger, results) = match Pinger::new(Some(256), Some(16)) {
        Ok((pinger, results)) => (pinger, results),
        Err(err) => crashln!("Failed to create pinger: {}", err),
    };

    let app_state = models::AppState {
        config: config.clone(),
        pinger: Arc::new(Mutex::new(pinger)),
        results: Arc::new(Mutex::new(results)),
    };

    let mut app = tide::with_state(app_state);

    sub.with_max_level(tracing::Level::INFO).init();
    app.with(TraceMiddleware::new());

    app.at("/").get(status);
    app.listen(config.settings.listen).await?;

    Ok(())
}
