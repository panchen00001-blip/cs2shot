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
            cycle_pool: vec![],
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

fn check_config(config: &Config, library: &[Crosshair]) -> Result<(), String> {
    for binding in &config.bindings {
        if !library.iter().any(|item| item.code == binding.code) {
            return Err(format!(
                "按键 {} 对应的准星不在库中，请重新选择",
                binding.key
            ));
        }
    }
    let mut seen = HashSet::new();
    for code in &config.cycle_pool {
        if !library.iter().any(|item| item.code == *code) {
            return Err("轮换池中的准星不在库中，请重新选择".into());
        }
        if !seen.insert(code) {
            return Err("轮换池中有重复的准星".into());
        }
    }

    let mut keys = HashSet::new();
    for key in config
        .bindings
        .iter()
        .map(|b| &b.key)
        .chain(config.cycle_enabled().then_some(&config.cycle_key))
    {
        if key.is_empty()
            || key.len() > 24
            || !key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
            || !keys.insert(key.to_ascii_lowercase())
        {
            return Err(format!("按键无效或重复：{key}"));
        }
    }
    Ok(())
}

#[tauri::command]
pub fn save_config(config: Config) -> Result<(), String> {
    check_config(&config, &file_conduct::read_library()?)?;
    file_conduct::save_config(&config).map_err(|e| e.to_string())
}

// 分享码也会用于文件名，先校验整组输入，再开始写入。
fn write_game_files(config: &Config, library: &[Crosshair]) -> Result<(), String> {
    check_cfg_path(&config.cfg_path)?;
    if config.bindings.is_empty() && !config.cycle_enabled() {
        return Err("请添加按键绑定，或设置轮换键并添加池成员".into());
    }
    check_config(config, library)?;
    let mut codes = Vec::new();
    for binding in &config.bindings {
        if !(1..=10).contains(&binding.slot) {
            return Err("武器槽位应为 1 至 10".into());
        }
        codes.push(&binding.code);
    }
    if config.cycle_enabled() {
        codes.extend(&config.cycle_pool);
    }

    // 绑定和池可以共用一条准星。每个文件只生成一次。
    let mut files = Vec::new();
    let mut names = HashSet::new();
    for code in codes {
        if !names.insert(code) {
            continue;
        }
        if code.len() != 46 || !code.bytes().all(|c| c.is_ascii_alphanumeric()) {
            return Err("准星代码格式不正确".into());
        }
        let content = crosshair_code_to_config(code).map_err(|e| e.to_string())?;
        files.push((code, content));
    }
    // 保留配置中的游戏 cfg 根目录。全部校验通过后才创建程序自己的输出目录。
    let dir = config.cfg_path.join(file_conduct::SCRIPT_DIR);
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("无法创建准星目录 {}：{e}", dir.display()))?;
    for (code, content) in files {
        file_conduct::generate_crosshair_config(&dir, code, &content)
            .map_err(|e| format!("写入准星失败：{e}"))?;
    }
    file_conduct::generate_switch_crosshair_config(&dir, config)
        .map_err(|e| format!("写入按键绑定失败：{e}"))?;
    Ok(())
}

fn apply_game_files(config: &Config, library: &[Crosshair]) -> Result<(), String> {
    // 先生成准星和切换脚本，成功后才在 cfg 根目录设置自动加载。
    write_game_files(config, library)?;
    crate::autoexec::ensure_autoexec(&config.cfg_path)
        .map_err(|e| format!("准星脚本已写入，但更新 autoexec.cfg 失败：{e}"))
}

#[tauri::command]
pub async fn apply_config(config: Config) -> Result<(), String> {
    apply_game_files(&config, &file_conduct::read_library()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const A: &str = "CSjr2Tvz9XsDauwU6euhQBnkOeYv9xSmTSMOnFCMzvMFhF";
    const B: &str = "CS2Rt4R9q329wNbsO5xJAcn9kNyNmtMAYwd9f3xsmsM8NN";
    const C: &str = "CSeECVnJUP3zU24U69cmcCCW22OaH7iZ7quXYosSfj5otX";

    fn example(dir: &Path) -> (Config, Vec<Crosshair>) {
        let cfg = dir.join("game/csgo/cfg");
        fs::create_dir_all(&cfg).unwrap();
        let config = Config {
            cfg_path: cfg,
            cycle_key: "F8".into(),
            cycle_pool: vec![C.into(), A.into()],
            bindings: vec![
                crate::config::Binding {
                    key: "1".into(),
                    slot: 1,
                    code: A.into(),
                },
                crate::config::Binding {
                    key: "2".into(),
                    slot: 2,
                    code: B.into(),
                },
            ],
        };
        let library = [A, B, C]
            .into_iter()
            .map(|s| Crosshair {
                name: s.into(),
                code: s.into(),
            })
            .collect();
        (config, library)
    }

    #[test]
    fn applying_twice_updates_bindings_and_registers_the_script_once() {
        let dir = tempfile::tempdir().unwrap();
        let (mut config, library) = example(dir.path());
        let autoexec = config.cfg_path.join("autoexec.cfg");
        fs::write(&autoexec, "exec practice\r\n").unwrap();
        apply_game_files(&config, &library).unwrap();
        config.bindings[0].key = "MOUSE4".into();
        apply_game_files(&config, &library).unwrap();
        let script = config.cfg_path.join("cs2shot/switch_crosshair.cfg");
        assert!(
            fs::read_to_string(script)
                .unwrap()
                .contains("bind \"MOUSE4\"")
        );
        assert_eq!(
            fs::read_to_string(autoexec).unwrap(),
            "exec practice\r\nexec cs2shot/switch_crosshair\r\n"
        );
    }

    #[test]
    fn failed_script_write_leaves_autoexec_alone() {
        let dir = tempfile::tempdir().unwrap();
        let (config, library) = example(dir.path());
        let autoexec = config.cfg_path.join("autoexec.cfg");
        fs::write(&autoexec, "exec practice").unwrap();
        fs::create_dir_all(config.cfg_path.join("cs2shot/switch_crosshair.cfg")).unwrap();
        assert!(apply_game_files(&config, &library).is_err());
        assert_eq!(fs::read_to_string(autoexec).unwrap(), "exec practice");
    }

    #[test]
    fn pool_controls_aliases_and_all_needed_files_exist() {
        let dir = tempfile::tempdir().unwrap();
        let (config, library) = example(dir.path());
        write_game_files(&config, &library).unwrap();
        let cfg = config.cfg_path.join("cs2shot");
        assert_eq!(fs::read_dir(&config.cfg_path).unwrap().count(), 1);
        let script = fs::read_to_string(cfg.join("switch_crosshair.cfg")).unwrap();
        assert!(script.contains(&format!("bind \"1\" \"slot1; exec cs2shot/{A}\"")));
        assert!(script.contains(&format!("bind \"2\" \"slot2; exec cs2shot/{B}\"")));
        assert!(script.contains(&format!(
            "alias \"cs2shot_0\" \"exec cs2shot/{C}; alias cs2shot_next cs2shot_1\""
        )));
        assert!(script.contains(&format!(
            "alias \"cs2shot_1\" \"exec cs2shot/{A}; alias cs2shot_next cs2shot_0\""
        )));
        assert!(
            !script
                .lines()
                .any(|s| s.starts_with("alias") && s.contains(B))
        );
        for code in [A, B, C] {
            assert!(cfg.join(format!("{code}.cfg")).is_file());
        }
        assert_eq!(fs::read_dir(cfg).unwrap().count(), 4);
    }

    #[test]
    fn reapply_updates_only_the_cs2shot_scripts() {
        let dir = tempfile::tempdir().unwrap();
        let (mut config, library) = example(dir.path());
        let root = &config.cfg_path;
        let existing = [
            root.join("autoexec.cfg"),
            root.join("switch_crosshair.cfg"),
            root.join(format!("{A}.cfg")),
        ];
        for path in &existing {
            fs::write(path, "exec practice\r\n").unwrap();
        }
        write_game_files(&config, &library).unwrap();
        config.bindings[0].key = "MOUSE4".into();
        write_game_files(&config, &library).unwrap();

        let output = root.join("cs2shot");
        let script = fs::read_to_string(output.join("switch_crosshair.cfg")).unwrap();
        assert!(script.contains(&format!("bind \"MOUSE4\" \"slot1; exec cs2shot/{A}\"")));
        assert!(!script.contains("bind \"1\""));
        assert_eq!(fs::read_dir(output).unwrap().count(), 4);
        for path in existing {
            assert_eq!(fs::read(path).unwrap(), b"exec practice\r\n");
        }
    }

    #[test]
    fn output_directory_conflict_does_not_fall_back_to_the_root() {
        let dir = tempfile::tempdir().unwrap();
        let (config, library) = example(dir.path());
        let conflict = config.cfg_path.join("cs2shot");
        fs::write(&conflict, "keep").unwrap();
        assert!(write_game_files(&config, &library).is_err());
        assert_eq!(fs::read_to_string(conflict).unwrap(), "keep");
        assert_eq!(fs::read_dir(&config.cfg_path).unwrap().count(), 1);
    }

    #[test]
    fn only_pool_no_weapon_binds() {
        let dir = tempfile::tempdir().unwrap();
        let (mut config, library) = example(dir.path());
        config.bindings.clear();
        write_game_files(&config, &library).unwrap();
        let script =
            fs::read_to_string(config.cfg_path.join("cs2shot/switch_crosshair.cfg")).unwrap();
        assert!(script.contains("bind \"F8\" \"cs2shot_next\""));
        assert!(!script.contains("slot"));
        config.cycle_key.clear();
        assert!(write_game_files(&config, &library).is_err());
    }

    #[test]
    fn old_config_and_empty_pool_do_not_infer_members() {
        let dir = tempfile::tempdir().unwrap();
        let (mut config, library) = example(dir.path());
        let old: Config = toml::from_str("cfg_path = 'cfg'\ncycle_key = 'F8'\n").unwrap();
        assert!(old.cycle_pool.is_empty());
        config.cycle_pool.clear();
        write_game_files(&config, &library).unwrap();
        let script =
            fs::read_to_string(config.cfg_path.join("cs2shot/switch_crosshair.cfg")).unwrap();
        assert!(!script.contains("alias"));
        assert!(!script.contains("F8"));
    }

    #[test]
    fn reject_invalid_pool_before_writing() {
        let dir = tempfile::tempdir().unwrap();
        let (mut config, library) = example(dir.path());
        config.cycle_pool.push(C.into());
        assert!(write_game_files(&config, &library).is_err());
        config.cycle_pool.pop();
        assert!(write_game_files(&config, &library[..2]).is_err());
        config.cycle_key = "1".into();
        assert!(write_game_files(&config, &library).is_err());
        assert_eq!(fs::read_dir(config.cfg_path).unwrap().count(), 0);
    }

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
