use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub cfg_path: PathBuf,
    pub crosshairs_file_path: PathBuf,
    pub cycle_key: String,
    pub bindings: Vec<Binding>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Binding {
    pub key: String,
    pub slot: u8,
    pub code: String,
}