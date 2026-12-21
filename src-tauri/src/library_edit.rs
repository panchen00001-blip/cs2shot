use crate::config::{Config, Crosshair, CrosshairLibrary};
use std::{fs, io::Write, path::Path};
use tempfile::NamedTempFile;
use toml_edit::{DocumentMut, value};

// 在原目录写好临时文件再替换，避免写入失败时截断用户的 TOML。
fn replace_file(dir: &Path, filename: &str, text: &str) -> Result<(), String> {
    let mut tmp = NamedTempFile::new_in(dir).map_err(|e| e.to_string())?;
    tmp.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
    tmp.persist(dir.join(filename))
        .map_err(|e| format!("无法写入 {filename}：{e}"))?;
    Ok(())
}

// 只改磁盘里已经保存的 code，不写入前端的草稿。
fn changed_config(
    dir: &Path,
    original: &str,
    new_code: Option<&str>,
) -> Result<Option<String>, String> {
    if new_code == Some(original) {
        return Ok(None);
    }
    let text = match fs::read_to_string(dir.join("config.toml")) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    let config: Config = toml::from_str(&text).map_err(|e| format!("无法检查绑定：{e}"))?;
    let bound = config.bindings.iter().any(|b| b.code == original);
    let pooled = config.cycle_pool.iter().any(|code| code == original);
    if !bound && !pooled {
        return Ok(None);
    }
    let Some(new_code) = new_code else {
        return Err("配置仍在使用这条准星，请先解除相关绑定或从轮换池移除，再保存配置".into());
    };

    let mut doc = text.parse::<DocumentMut>().map_err(|e| e.to_string())?;
    if bound {
        let rows = doc
            .get_mut("bindings")
            .and_then(|v| v.as_array_of_tables_mut())
            .ok_or("无法更新配置中的 [[bindings]]")?;
        for row in rows.iter_mut() {
            if row["code"].as_str() == Some(original) {
                row["code"] = value(new_code);
            }
        }
    }
    if pooled {
        let pool = doc
            .get_mut("cycle_pool")
            .and_then(|v| v.as_array_mut())
            .ok_or("无法更新配置中的 cycle_pool")?;
        for code in pool.iter_mut() {
            if code.as_str() == Some(original) {
                *code = new_code.into();
            }
        }
    }
    Ok(Some(doc.to_string()))
}

/// 按原分享码定位一条准星。只有绑定和轮换池都没有引用时才允许删除。
pub fn change(
    dir: &Path,
    original: &str,
    replacement: Option<Crosshair>,
) -> Result<Vec<Crosshair>, String> {
    let source = fs::read_to_string(dir.join("crosshairs.toml")).map_err(|e| e.to_string())?;
    let mut doc = source.parse::<DocumentMut>().map_err(|e| e.to_string())?;
    let entries = doc
        .get_mut("crosshairs")
        .and_then(|v| v.as_array_of_tables_mut())
        .ok_or("找不到准星库中的 [[crosshairs]]")?;
    let mut found = entries
        .iter()
        .enumerate()
        .filter(|(_, row)| row.get("code").and_then(|v| v.as_str()) == Some(original));
    let (index, _) = found.next().ok_or("这条准星已不存在，请重新加载")?;
    if found.next().is_some() {
        return Err("准星库中存在重复代码，请检查 crosshairs.toml".into());
    }
    drop(found);

    if let Some(item) = &replacement {
        if item.code != original
            && entries
                .iter()
                .any(|row| row.get("code").and_then(|v| v.as_str()) == Some(item.code.as_str()))
        {
            return Err("这条准星代码已经在库中".into());
        }
        let row = entries.get_mut(index).ok_or("找不到这条准星")?;
        row["name"] = value(&item.name);
        if item.code != original {
            row["code"] = value(&item.code);
        }
    } else {
        entries.remove(index);
    }

    // 删空后只移除准星表，保留其他字段，并允许下次追加 [[crosshairs]]。
    if entries.is_empty() {
        doc.remove("crosshairs");
    }
    let text = doc.to_string();
    let library: CrosshairLibrary = toml::from_str(&text).map_err(|e| e.to_string())?;
    let config = changed_config(dir, original, replacement.as_ref().map(|c| c.code.as_str()))?;
    replace_file(dir, "crosshairs.toml", &text)?;
    if let Some(config) = config
        && let Err(error) = replace_file(dir, "config.toml", &config)
    {
        replace_file(dir, "crosshairs.toml", &source)
            .map_err(|rollback| format!("{error}。恢复准星库失败：{rollback}"))?;
        return Err(error);
    }
    Ok(library.crosshairs)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONFIG: &str = r#"cfg_path = "cfg"
cycle_key = "F8"
[[bindings]]
key = "1"
slot = 1
code = "A"
[[bindings]]
key = "2"
slot = 2
code = "A"
"#;
    const LIBRARY: &str = "[[crosshairs]]\nname = '原名'\ncode = 'A'\n\n[[crosshairs]]\nname = '另一个'\ncode = 'B'\n";

    fn setup() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("config.toml"), CONFIG).unwrap();
        fs::write(dir.path().join("crosshairs.toml"), LIBRARY).unwrap();
        dir
    }

    fn item(code: &str) -> Crosshair {
        Crosshair {
            name: "新名称".into(),
            code: code.into(),
        }
    }

    #[test]
    fn editing_keeps_all_keys_slots_and_order() {
        let dir = setup();
        let config = dir.path().join("config.toml");
        let items = change(dir.path(), "A", Some(item("A"))).unwrap();
        assert_eq!(items[0].name, "新名称");
        assert_eq!(fs::read_to_string(&config).unwrap(), CONFIG);
        change(dir.path(), "A", Some(item("C"))).unwrap();
        assert_eq!(
            fs::read_to_string(config).unwrap(),
            CONFIG.replace("\"A\"", "\"C\"")
        );
    }

    #[test]
    fn pool_entries_are_protected_even_with_the_key_cleared() {
        let dir = setup();
        let path = dir.path().join("config.toml");
        let source = "cfg_path = 'cfg'\ncycle_key = ''\ncycle_pool = ['B', 'A']\n";
        fs::write(&path, source).unwrap();
        assert!(change(dir.path(), "A", None).is_err());
        change(dir.path(), "A", Some(item("C"))).unwrap();
        let config: Config = toml::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        assert_eq!(config.cycle_pool, ["B", "C"]);
        assert!(config.bindings.is_empty());
    }

    #[test]
    fn updating_a_shared_code_keeps_both_orders() {
        let dir = setup();
        let path = dir.path().join("config.toml");
        fs::write(&path, format!("cycle_pool = ['B', 'A']\n{CONFIG}")).unwrap();
        change(dir.path(), "A", Some(item("C"))).unwrap();
        let config: Config = toml::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        assert_eq!(config.cycle_pool, ["B", "C"]);
        assert_eq!(config.bindings[0].code, "C");
        assert_eq!(config.bindings[1].code, "C");
    }

    #[test]
    fn deleting_last_entry_preserves_other_fields() {
        let dir = setup();
        let path = dir.path().join("crosshairs.toml");
        fs::write(
            &path,
            "version = 1\n[[crosshairs]]\nname = '其他'\ncode = 'B'\n",
        )
        .unwrap();
        assert!(change(dir.path(), "B", None).unwrap().is_empty());
        assert_eq!(fs::read_to_string(path).unwrap().trim(), "version = 1");
    }

    #[test]
    fn bound_deletion_and_duplicate_code_leave_files_untouched() {
        let dir = setup();
        assert!(change(dir.path(), "A", None).is_err());
        assert!(change(dir.path(), "A", Some(item("B"))).is_err());
        assert_eq!(
            fs::read_to_string(dir.path().join("crosshairs.toml")).unwrap(),
            LIBRARY
        );
        assert_eq!(
            fs::read_to_string(dir.path().join("config.toml")).unwrap(),
            CONFIG
        );
        let remaining = change(dir.path(), "B", None).unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].code, "A");
    }
}
