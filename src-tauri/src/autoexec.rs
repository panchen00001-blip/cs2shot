use crate::file_conduct::{SWITCH_CFG, exec_path};
use std::fs::OpenOptions;
use std::io::{self, Read, Write};
use std::path::Path;

// 仅在应用到游戏时调用。已有文件只追加，不改动原来的字节。
pub fn ensure_autoexec(cfg_dir: &Path) -> io::Result<()> {
    let mut file = OpenOptions::new()
        .read(true)
        .append(true)
        .create(true)
        .open(cfg_dir.join("autoexec.cfg"))?;

    // 防止两个程序同时检查并重复追加。
    file.try_lock()?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    if bytes.contains(&0) || bytes.starts_with(&[0xff, 0xfe]) || bytes.starts_with(&[0xfe, 0xff]) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "autoexec.cfg 可能是 UTF-16 或二进制文件，已跳过追加。请检查文件编码。",
        ));
    }

    // 文本只用于检查，避免重新编码原有的中文注释。
    let text = String::from_utf8_lossy(&bytes);
    let text = text.trim_start_matches('\u{feff}');
    let target = exec_path(SWITCH_CFG.trim_end_matches(".cfg"));
    if text.lines().any(|line| has_switch_exec(line, &target)) {
        return Ok(());
    }

    // 沿用已有换行风格，最后一行没有换行时先补一个。
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let prefix = if text.is_empty() || text.ends_with('\n') {
        ""
    } else {
        newline
    };
    file.write_all(format!("{prefix}exec {target}{newline}").as_bytes())
}

// 识别同一行中的多条命令，忽略注释以及 bind、alias 引号里的内容。
fn has_switch_exec(line: &str, target: &str) -> bool {
    let mut quoted = false;
    let mut start = 0;
    let mut chars = line.char_indices();
    while let Some((i, ch)) = chars.next() {
        match ch {
            '\\' if quoted => {
                chars.next();
            }
            '"' => quoted = !quoted,
            '/' if !quoted && line[i..].starts_with("//") => {
                return is_switch_exec(&line[start..i], target);
            }
            ';' if !quoted => {
                if is_switch_exec(&line[start..i], target) {
                    return true;
                }
                start = i + 1;
            }
            _ => {}
        }
    }
    is_switch_exec(&line[start..], target)
}

fn is_switch_exec(command: &str, target: &str) -> bool {
    let mut words = command.split_ascii_whitespace();
    let (Some(verb), Some(file)) = (words.next(), words.next()) else {
        return false;
    };
    let file = file
        .trim_matches('"')
        .replace('\\', "/")
        .to_ascii_lowercase();
    verb.eq_ignore_ascii_case("exec")
        && file
            .strip_suffix(".cfg")
            .unwrap_or(&file)
            .eq_ignore_ascii_case(target)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn creates_once_at_cfg_root() {
        let dir = tempfile::tempdir().unwrap();
        ensure_autoexec(dir.path()).unwrap();
        ensure_autoexec(dir.path()).unwrap();
        let content = fs::read_to_string(dir.path().join("autoexec.cfg")).unwrap();
        assert_eq!(content, "exec cs2shot/switch_crosshair\n");
    }

    #[test]
    fn keeps_original_bytes_and_adds_a_missing_newline() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("autoexec.cfg");
        let before = "\u{feff}// 跑图\r\nexec practice\r\n// exec cs2shot/switch_crosshair";
        fs::write(&path, before).unwrap();
        ensure_autoexec(dir.path()).unwrap();
        ensure_autoexec(dir.path()).unwrap();
        assert_eq!(
            fs::read_to_string(path).unwrap(),
            format!("{before}\r\nexec cs2shot/switch_crosshair\r\n")
        );
    }

    #[test]
    fn rejects_utf16_without_changing_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("autoexec.cfg");
        let before = [0xff, 0xfe, b'e', 0];
        fs::write(&path, before).unwrap();
        let error = ensure_autoexec(dir.path()).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert_eq!(fs::read(path).unwrap(), before);
    }

    #[test]
    fn recognizes_an_existing_command_and_ignores_text_in_quotes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("autoexec.cfg");
        let before = "exec practice; EXEC \"cs2shot/switch_crosshair.cfg\" // 已启用";
        fs::write(&path, before).unwrap();
        ensure_autoexec(dir.path()).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), before);
        let bind = "bind \"F8\" \"echo abc; exec cs2shot/switch_crosshair;\"\n";
        fs::write(&path, bind).unwrap();
        ensure_autoexec(dir.path()).unwrap();
        assert_eq!(
            fs::read_to_string(path).unwrap(),
            format!("{bind}exec cs2shot/switch_crosshair\n")
        );
    }
}
