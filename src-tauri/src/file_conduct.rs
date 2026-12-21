use rfd::FileDialog;
use std::path::PathBuf;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader};
use crate::config::Config;

//选择CS2的cfg文件夹并保存至配置文件
pub fn select_game_file() -> Option<PathBuf> {
    let folder = FileDialog::new()
        .set_title("请选择CS2的cfg文件夹")
        .pick_folder();

    match &folder {
        Some(path) => {
            println!("选择的路径为: {}", path.display());

        }
        None => {
            println!("未选择路径");
        }
    };

    // 将选择的路径保存到配置文件中
    if let Some(path) = &folder {
        let mut config = read_config().unwrap();
        config.cfg_path = path.clone();
        save_config(&config).expect("Failed to save config");
    }


    folder
}

//选择本地存储的准星设置文件并保存至配置文件
pub fn select_crosshairs_file() -> Option<PathBuf> {
    let file = FileDialog::new()
        .set_title("请选择本地存储的准星设置文件")
        .add_filter("文本文件", &["txt"])
        .pick_file();

    match &file {
        Some(path) => {
            println!("选择的路径为: {}", path.display());
        }
        None => {
            println!("未选择路径");
        }
    };

    // 将选择的路径保存到配置文件中
    if let Some(path) = &file {
        let mut config = read_config().unwrap();
        config.crosshairs_file_path = path.clone();
        save_config(&config).expect("Failed to save config");
    }

    file
}

//读入本地存储的准星设置
pub fn read_crosshairs()->io::Result<Vec<String>>{
    let file = File::open("crosshairs.txt")?;
    let reader = BufReader::new(file);

    let mut crosshairs = Vec::new();
    for line in reader.lines(){
        let line = line?;
        let code = line.trim();
        if !code.is_empty() {
            crosshairs.push(code.to_string());
        }
    }
    Ok(crosshairs)
}

//读取配置文件
pub fn read_config() -> Result<Config, Box<dyn std::error::Error>> {
    let content = fs::read_to_string("config.toml")?;

    let config: Config = toml::from_str(&content)?;

    Ok(config)
}

//保存配置文件
pub fn save_config(config: &Config)-> Result<(), Box<dyn std::error::Error>>
{
    let content = toml::to_string_pretty(config)?;

    fs::write("config.toml", content)?;

    Ok(())
}

//生成切换准星的配置文件
pub fn generate_switch_crosshair_config() -> io::Result<String> {
    let config = read_config().expect("Failed to read config");
    let mut cfg = String::new();

    for binding in &config.bindings {
        let command = format!(
            "bind \"{}\" \"slot{}; exec {}\"\n",
            binding.key,
            binding.slot,
            binding.code
        );

        cfg.push_str(&command);
    }

    let cfg_file_path = config.cfg_path.join("switch_crosshair.cfg");
    std::fs::write(&cfg_file_path, &cfg)?;

    Ok(cfg)
}

//生成单个准星转换配置文件配置至游戏cfg文件夹
pub fn generate_crosshair_config(cfg_path:PathBuf,crosshair_code: &str,crosshair_config: String) -> io::Result<String> {
    let cfg_file_path = cfg_path.join(format!("{}.cfg", crosshair_code));
    std::fs::write(&cfg_file_path, crosshair_config)?;
    Ok(cfg_file_path.to_string_lossy().into_owned())
}