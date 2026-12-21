use serde::{Deserialize, Serialize};
use std::path::PathBuf;


// 以下是对config.toml的解析结构体定义。
#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub cfg_path: PathBuf,
    pub cycle_key: String,
    #[serde(default)]
    pub cycle_pool: Vec<String>,
    #[serde(default)]
    pub bindings: Vec<Binding>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Binding {
    pub key: String,
    pub slot: u8,
    pub code: String,
}

// 当 cycle_key 或 cycle_pool 为空时，cycle 功能被禁用。此函数用于判断 cycle 功能是否启用。
impl Config {
    pub fn cycle_enabled(&self) -> bool {
        !self.cycle_key.is_empty() && !self.cycle_pool.is_empty()
    }
}

// 以下是对crosshairs.toml的解析结构体定义。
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
