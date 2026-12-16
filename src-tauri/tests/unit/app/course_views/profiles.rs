use super::*;
use std::fs;

#[test]
fn cleanup_keeps_saved_accounts_and_ignores_unrelated_entries() -> Result<()> {
    let root = std::env::temp_dir().join(format!("uxs-profiles-{}", Uuid::new_v4()));
    let mut config = Config::default();
    let active = config.tabs.get_mut().active;
    let background = Uuid::new_v4();
    let deleted = Uuid::new_v4();
    config.tabs.get_mut().items.push(crate::config::tabs::Tab {
        id: background,
        name: "后台账号".into(),
    });
    config
        .paths
        .files
        .insert("config".into(), root.with_extension("toml"));
    let keep = save_accounts(&config)?;
    assert_eq!(keep, HashSet::from([active, background]));
    fs::remove_file(&config.paths.files["config"])?;
    cleanup_directories(&root, &keep)?;
    fs::create_dir(&root)?;
    let retained = [
        active.to_string(),
        background.to_string(),
        "NetworkCache".to_string(),
        deleted.simple().to_string(),
    ];
    for name in &retained {
        fs::create_dir(root.join(name))?;
    }
    let file = root.join(Uuid::new_v4().to_string());
    fs::write(&file, "unrelated")?;
    let old = root.join(deleted.to_string());
    fs::create_dir_all(old.join("nested"))?;
    fs::write(old.join("nested/data"), "old")?;
    assert_eq!(
        cleanup_directories(&root, &keep)?,
        CleanupStats {
            kept: 2,
            removed: 1,
            failed: 0
        }
    );
    assert_eq!(
        cleanup_directories(&root, &keep)?,
        CleanupStats {
            kept: 2,
            removed: 0,
            failed: 0
        }
    );
    assert!(!old.exists());
    assert!(file.is_file());
    assert!(retained.iter().all(|name| root.join(name).is_dir()));
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn failed_save_and_invalid_selection_never_produce_a_cleanup_list() {
    let mut config = Config::default();
    let path = std::env::temp_dir().join(Uuid::new_v4().to_string());
    config
        .paths
        .files
        .insert("config".into(), path.join("missing/config.toml"));
    assert!(save_accounts(&config).is_err());
    config.paths.files.insert("config".into(), path.clone());
    config.tabs.get_mut().items.clear();
    assert!(save_accounts(&config).is_err());
    assert!(!path.exists());
}
