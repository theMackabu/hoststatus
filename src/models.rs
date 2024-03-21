use serde::{Deserialize, Serialize};
use serde_json::value::Value;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Response {
    pub(crate) online: bool,
    pub(crate) latency: Value,
    pub(crate) host: String,
    pub(crate) origin: String,
    pub(crate) description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Config {
    pub(crate) settings: Settings,
    pub(crate) hostnames: BTreeMap<String, Host>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Settings {
    pub(crate) origin: String,
    pub(crate) index: String,
    pub(crate) listen: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Host {
    pub(crate) enabled: bool,
    pub(crate) ip: String,
    pub(crate) description: String,
}
