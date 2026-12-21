use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub cfg_path: PathBuf,
    pub cycle_key: String,
    pub bindings: Vec<Binding>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Binding {
    pub key: String,
    pub slot: u8,
    pub code: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Crosshair {
    pub name: String,
    pub code: String,
}

// 对应 crosshairs.toml 中多条 [[crosshairs]] 记录。
#[derive(Debug, Deserialize)]
pub struct CrosshairLibrary {
    #[serde(default)]
    pub crosshairs: Vec<Crosshair>,
}
