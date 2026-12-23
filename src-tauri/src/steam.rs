#[cfg(windows)]
use crate::file_conduct;
#[cfg(windows)]
use std::{ffi::OsString, path::PathBuf, process::Command};
#[cfg(windows)]
use winreg::{
    RegKey,
    enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE},
};

// Steam 客户端和游戏库可以在不同的盘，不能从游戏的 cfg 路径推断 steam.exe。
#[cfg(windows)]
fn find_steam() -> Option<PathBuf> {
    let user = RegKey::predef(HKEY_CURRENT_USER);
    let machine = RegKey::predef(HKEY_LOCAL_MACHINE);
    let locations = [
        (&user, r"Software\Valve\Steam", "SteamExe"),
        (&user, r"Software\Valve\Steam", "SteamPath"),
        (&machine, r"SOFTWARE\Valve\Steam", "InstallPath"),
        (&machine, r"SOFTWARE\WOW6432Node\Valve\Steam", "InstallPath"),
    ];
    locations.into_iter().find_map(|(root, key, name)| {
        let value: OsString = root.open_subkey(key).ok()?.get_value(name).ok()?;
        let mut path = PathBuf::from(value);
        if name != "SteamExe" {
            path.push("steam.exe");
        }
        let valid = path.is_absolute()
            && path.file_name()?.eq_ignore_ascii_case("steam.exe")
            && path.is_file();
        valid.then_some(path)
    })
}

#[cfg(windows)]
fn launch_command(running: bool, steam: Option<PathBuf>) -> Result<Command, String> {
    if running {
        return Err("CS2 已在运行，本次只写入了配置文件。".into());
    }
    let exe = steam.ok_or("未找到 Steam 客户端，请先打开 Steam 后重试。")?;
    let mut command = Command::new(exe);
    // 仅这次启动附加 +exec，不改用户的启动选项或 autoexec.cfg。
    command.args(["-applaunch", "730", "+exec"]);
    command.arg(file_conduct::exec_path(file_conduct::SWITCH_CFG));
    Ok(command)
}

#[cfg(windows)]
pub fn launch_cs2() -> Result<(), String> {
    let running = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(r"Software\Valve\Steam\Apps\730")
        .and_then(|key| key.get_value::<u32, _>("Running"))
        .is_ok_and(|value| value != 0);
    launch_command(running, find_steam())?
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("未能启动 Steam。{e}"))
}

#[cfg(not(windows))]
pub fn launch_cs2() -> Result<(), String> {
    Err("目前只支持在 Windows 上通过 Steam 启动 CS2。".into())
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn supplies_only_the_one_time_launch_arguments() {
        let steam = PathBuf::from(r"E:\游戏 软件\Steam\steam.exe");
        let command = launch_command(false, Some(steam.clone())).unwrap();
        assert_eq!(command.get_program(), steam.as_os_str());
        assert!(command.get_args().eq([
            "-applaunch",
            "730",
            "+exec",
            "cs2shot/switch_crosshair.cfg"
        ]));
    }

    #[test]
    fn no_command_for_running_game_or_missing_steam() {
        let steam = PathBuf::from(r"D:\Steam\steam.exe");
        assert!(launch_command(true, Some(steam)).is_err());
        assert!(launch_command(false, None).is_err());
    }
}
