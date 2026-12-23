use crate::config::{Config, Crosshair, CrosshairLibrary};
use rfd::FileDialog;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub const SCRIPT_DIR: &str = "cs2shot";
pub const SWITCH_CFG: &str = "switch_crosshair.cfg";

// CS2 的 exec 和 Steam 的 +exec 都从游戏 cfg 目录解析路径，统一使用正斜杠。
pub fn exec_path(name: &str) -> String {
    format!("{SCRIPT_DIR}/{name}")
}

// 选择路径只更新前端草稿，点击保存后再写入配置。
pub fn select_game_file() -> Option<PathBuf> {
    FileDialog::new()
        .set_title("请选择CS2的cfg文件夹")
        .pick_folder()
}

pub fn get_data_dir() -> io::Result<PathBuf> {
    let mut dir = if cfg!(debug_assertions) {
        // 开发环境
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    } else {
        // 发布环境
        std::env::current_exe()?
    };
    dir.pop();
    dir.push("data");

    fs::create_dir_all(&dir)?;
    Ok(dir)
}

// 路径由应用决定，用户只需选择游戏的 cfg 目录。
fn read_library_text() -> Result<String, String> {
    let path = get_data_dir()
        .map_err(|e| e.to_string())?
        .join("crosshairs.toml");
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(String::new()),
        Err(e) => return Err(e.to_string()),
    };
    Ok(text.trim_start_matches('\u{feff}').to_owned())
}

pub fn read_library() -> Result<Vec<Crosshair>, String> {
    let text = read_library_text()?;
    if text.trim().is_empty() {
        return Ok(Vec::new());
    }

    let library: CrosshairLibrary =
        toml::from_str(&text).map_err(|e| format!("准星库格式错误：{e}"))?;
    Ok(library.crosshairs)
}

pub fn append_crosshair(item: &Crosshair) -> Result<(), String> {
    let path = get_data_dir()
        .map_err(|e| e.to_string())?
        .join("crosshairs.toml");
    let record = toml::to_string(item).map_err(|e| e.to_string())?;
    let addition = format!("\n[[crosshairs]]\n{}\n", record.trim_end());
    // 先试着解析追加后的内容，避免把不兼容的 TOML 写回磁盘。
    let combined = read_library_text()? + &addition;
    toml::from_str::<CrosshairLibrary>(&combined)
        .map_err(|e| format!("无法追加准星，请检查 [[crosshairs]] 格式：{e}"))?;

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    file.write_all(addition.as_bytes())
        .map_err(|e| e.to_string())
}

//读取配置文件
pub fn read_config() -> Result<Config, Box<dyn std::error::Error>> {
    let path = get_data_dir()?.join("config.toml");
    let content = fs::read_to_string(path)?;
    let config: Config = toml::from_str(&content)?;

    Ok(config)
}

//保存配置文件
pub fn save_config(config: &Config) -> Result<(), Box<dyn std::error::Error>> {
    let path = get_data_dir()?.join("config.toml");
    let content = toml::to_string_pretty(config)?;
    fs::write(&path, content)?;

    Ok(())
}

// 绑定脚本和它引用的准星文件放在同一子目录。
pub fn generate_switch_crosshair_config(dir: &Path, config: &Config) -> io::Result<()> {
    let mut cfg = String::new();

    for binding in &config.bindings {
        let command = format!(
            "bind \"{}\" \"slot{}; exec {}\"\n",
            binding.key,
            binding.slot,
            exec_path(&binding.code)
        );

        cfg.push_str(&command);
    }

    // 池里的顺序就是轮换顺序，轮换只切准星。
    if config.cycle_enabled() {
        let codes = &config.cycle_pool;
        for (i, code) in codes.iter().enumerate() {
            let next = (i + 1) % codes.len();
            let script = exec_path(code);
            cfg.push_str(&format!(
                "alias \"cs2shot_{i}\" \"exec {script}; alias cs2shot_next cs2shot_{next}\"\n"
            ));
        }
        cfg.push_str("alias \"cs2shot_next\" \"cs2shot_0\"\n");
        cfg.push_str(&format!("bind \"{}\" \"cs2shot_next\"\n", config.cycle_key));
    }
    fs::write(dir.join(SWITCH_CFG), cfg)
}

pub fn generate_crosshair_config(dir: &Path, code: &str, content: &str) -> io::Result<()> {
    fs::write(dir.join(format!("{code}.cfg")), content)
}
