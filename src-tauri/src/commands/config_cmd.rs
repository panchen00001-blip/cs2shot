use crate::{
    config::{Config, Crosshair},
    crosshair::crosshair_code_to_config,
    file_conduct, library_edit,
};
use serde::Serialize;
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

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
    cfg_error: Option<&'static str>,
}

// Steam 账号目录也有一个 cfg 文件夹，但游戏的 exec 从安装目录读取脚本。
fn check_cfg_path(path: &Path) -> Result<(), &'static str> {
    if !path.is_dir() {
        return Err(r"找不到游戏 CFG 目录，请选择 CS2 安装目录下的 game\csgo\cfg。");
    }
    let mut parts = path.iter().rev();
    for expected in ["cfg", "csgo", "game"] {
        if !parts
            .next()
            .is_some_and(|part| part.eq_ignore_ascii_case(expected))
        {
            return Err(
                r"请选择 CS2 安装目录下的 game\csgo\cfg。游戏的 exec 命令无法读取 Steam 账号目录 730\local\cfg 中的脚本。",
            );
        }
    }
    Ok(())
}

#[tauri::command]
pub fn inspect_paths(cfg_path: PathBuf) -> PathInfo {
    PathInfo {
        cfg_error: check_cfg_path(&cfg_path).err(),
    }
}

#[tauri::command]
pub fn get_crosshairs() -> Result<Vec<Crosshair>, String> {
    file_conduct::read_library()
}

fn checked_crosshair(name: String, code: String) -> Result<Crosshair, String> {
    let name = name.trim().to_owned();
    let code = code.trim().to_owned();
    if name.is_empty() {
        return Err("请填写准星名称".into());
    }
    crosshair_code_to_config(&code).map_err(|e| e.to_string())?;
    Ok(Crosshair { name, code })
}

#[tauri::command]
pub fn add_crosshair(name: String, code: String) -> Result<Vec<Crosshair>, String> {
    let item = checked_crosshair(name, code)?;
    let mut library = file_conduct::read_library()?;
    if library.iter().any(|entry| entry.code == item.code) {
        return Err("这条准星代码已经在库中".into());
    }
    file_conduct::append_crosshair(&item)?;
    library.push(item);
    Ok(library)
}

#[tauri::command]
pub fn update_crosshair(
    original: String,
    replacement: Crosshair,
) -> Result<Vec<Crosshair>, String> {
    let item = checked_crosshair(replacement.name, replacement.code)?;
    let dir = file_conduct::get_data_dir().map_err(|e| e.to_string())?;
    library_edit::change(&dir, &original, Some(item))
}

#[tauri::command]
pub fn delete_crosshair(code: String) -> Result<Vec<Crosshair>, String> {
    let dir = file_conduct::get_data_dir().map_err(|e| e.to_string())?;
    library_edit::change(&dir, &code, None)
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
    check_cfg_path(&config.cfg_path)?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn accepts_existing_game_cfg_in_any_steam_library() {
        let library = tempfile::tempdir().unwrap();
        let cfg = library.path().join("自定义位置/Game/CSGO/Cfg");
        assert!(check_cfg_path(&cfg).is_err());
        fs::create_dir_all(&cfg).unwrap();
        assert!(inspect_paths(cfg).cfg_error.is_none());
    }

    #[test]
    fn rejects_existing_user_and_unrelated_cfg_folders() {
        let steam = tempfile::tempdir().unwrap();
        for folder in ["userdata/123/730/local/cfg", "cfg", "othergame/csgo/cfg"] {
            let cfg = steam.path().join(folder);
            fs::create_dir_all(&cfg).unwrap();
            let message = inspect_paths(cfg).cfg_error.unwrap();
            assert!(message.contains(r"game\csgo\cfg"));
        }
    }
}
