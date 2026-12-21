use crate::{
    config::{Config, Crosshair},
    crosshair::crosshair_code_to_config,
    file_conduct,
};
use serde::Serialize;
use std::{collections::HashSet, path::PathBuf};

#[tauri::command]
pub fn get_config() -> Result<Config, String> {
    let file = file_conduct::get_data_dir()
        .map_err(|e| e.to_string())?
        .join("config.toml");
    if !file.try_exists().map_err(|e| e.to_string())? {
        return Ok(Config {
            cfg_path: PathBuf::new(),
            cycle_key: "F8".into(),
            bindings: vec![],
        });
    }
    file_conduct::read_config().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn choose_path() -> Option<PathBuf> {
    file_conduct::select_game_file()
}

#[derive(Serialize)]
pub struct PathInfo {
    cfg_exists: bool,
}

#[tauri::command]
pub fn inspect_paths(cfg_path: PathBuf) -> PathInfo {
    PathInfo {
        cfg_exists: cfg_path.is_dir(),
    }
}

#[tauri::command]
pub fn get_crosshairs() -> Result<Vec<Crosshair>, String> {
    file_conduct::read_library()
}

#[tauri::command]
pub fn add_crosshair(name: String, code: String) -> Result<Vec<Crosshair>, String> {
    let name = name.trim().to_owned();
    let code = code.trim().to_owned();
    if name.is_empty() {
        return Err("请填写准星名称".into());
    }
    crosshair_code_to_config(&code).map_err(|e| e.to_string())?;

    let mut library = file_conduct::read_library()?;
    if library.iter().any(|item| item.code == code) {
        return Err("这条准星代码已经在库中".into());
    }
    let item = Crosshair { name, code };
    file_conduct::append_crosshair(&item)?;
    library.push(item);
    Ok(library)
}

fn check_bindings(config: &Config) -> Result<(), String> {
    let library = file_conduct::read_library()?;
    for binding in &config.bindings {
        if !library.iter().any(|item| item.code == binding.code) {
            return Err(format!(
                "按键 {} 对应的准星不在库中，请重新选择",
                binding.key
            ));
        }
    }
    Ok(())
}

#[tauri::command]
pub fn save_config(config: Config) -> Result<(), String> {
    check_bindings(&config)?;
    file_conduct::save_config(&config).map_err(|e| e.to_string())
}

// 分享码也会用于文件名，先校验整组输入，再开始写入。
#[tauri::command]
pub async fn apply_config(config: Config) -> Result<(), String> {
    if !config.cfg_path.is_dir() {
        return Err("请先选择有效的游戏 CFG 目录".into());
    }
    if config.bindings.is_empty() {
        return Err("请至少添加一个绑定".into());
    }
    check_bindings(&config)?;
    let mut keys = HashSet::new();
    let mut files = Vec::new();
    let mut names = HashSet::new();
    for binding in &config.bindings {
        if !(1..=10).contains(&binding.slot) {
            return Err("武器槽位应为 1 至 10".into());
        }
        let code = &binding.code;
        if code.len() != 46 || !code.bytes().all(|c| c.is_ascii_alphanumeric()) {
            return Err("准星代码格式不正确".into());
        }
        let content = crosshair_code_to_config(code).map_err(|e| e.to_string())?;
        if names.insert(code) {
            files.push((code, content));
        }
    }
    for key in config
        .bindings
        .iter()
        .map(|b| &b.key)
        .chain(Some(&config.cycle_key).filter(|k| !k.is_empty()))
    {
        if key.is_empty()
            || key.len() > 24
            || !key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
            || !keys.insert(key.to_ascii_lowercase())
        {
            return Err(format!("按键无效或重复：{key}"));
        }
    }
    for (code, content) in files {
        file_conduct::generate_crosshair_config(config.cfg_path.clone(), code, content)
            .map_err(|e| format!("写入准星失败：{e}"))?;
    }
    file_conduct::generate_switch_crosshair_config(&config)
        .map_err(|e| format!("写入按键绑定失败：{e}"))?;
    Ok(())
}