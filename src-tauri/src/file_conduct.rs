use crate::config::Config;
use rfd::FileDialog;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};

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

//选择本地存储的准星设置文件
pub fn select_crosshairs_file() -> Option<PathBuf> {
    FileDialog::new()
        .set_title("请选择本地存储的准星设置文件")
        .add_filter("文本文件", &["txt"])
        .pick_file()
}

//读入本地存储的准星设置
pub fn read_crosshairs(path: &Path) -> io::Result<Vec<String>> {
    let file = File::open(get_data_dir()?.join(path))?;
    let reader = BufReader::new(file);

    let mut crosshairs = Vec::new();
    for line in reader.lines() {
        let line = line?;
        let code = line.trim_start_matches('\u{feff}').trim();
        if !code.is_empty() {
            crosshairs.push(code.to_string());
        }
    }
    Ok(crosshairs)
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
