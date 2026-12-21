use crate::config::{Config, Crosshair, CrosshairLibrary};
use rfd::FileDialog;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::PathBuf;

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

//生成切换准星的配置文件
pub fn generate_switch_crosshair_config(config: &Config) -> io::Result<String> {
    let mut cfg = String::new();

    for binding in &config.bindings {
        let command = format!(
            "bind \"{}\" \"slot{}; exec {}\"\n",
            binding.key, binding.slot, binding.code
        );

        cfg.push_str(&command);
    }

    // 顺序切换只改变准星，不切换武器。同一准星只进入循环一次。
    if !config.cycle_key.is_empty() && !config.bindings.is_empty() {
        let mut seen = std::collections::HashSet::new();
        let codes: Vec<_> = config
            .bindings
            .iter()
            .map(|binding| &binding.code)
            .filter(|code| seen.insert(*code))
            .collect();
        for (i, code) in codes.iter().enumerate() {
            let next = (i + 1) % codes.len();
            cfg.push_str(&format!(
                "alias \"cs2shot_{i}\" \"exec {code}; alias cs2shot_next cs2shot_{next}\"\n"
            ));
        }
        cfg.push_str("alias \"cs2shot_next\" \"cs2shot_0\"\n");
        cfg.push_str(&format!("bind \"{}\" \"cs2shot_next\"\n", config.cycle_key));
    }
    let cfg_file_path = config.cfg_path.join("switch_crosshair.cfg");
    std::fs::write(&cfg_file_path, &cfg)?;

    Ok(cfg)
}

//生成单个准星转换配置文件配置至游戏cfg文件夹
pub fn generate_crosshair_config(
    cfg_path: PathBuf,
    crosshair_code: &str,
    crosshair_config: String,
) -> io::Result<String> {
    let cfg_file_path = cfg_path.join(format!("{}.cfg", crosshair_code));
    std::fs::write(&cfg_file_path, crosshair_config)?;
    Ok(cfg_file_path.to_string_lossy().into_owned())
}