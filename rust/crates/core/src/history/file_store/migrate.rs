use super::super::{json, view};
use super::{archive, provider_dir, recent, split_window};
use std::fs;
use std::path::Path;

/// 把旧版数据迁入分段结构：单文件 history.json 拆成冷热文件，
/// 上一版 archive.ndjson 拆成按月归档。
pub(super) fn run(root: &Path) -> Result<bool, String> {
    let history = migrate_history_file(root)?;
    let archives = migrate_archives(root)?;
    Ok(history || archives)
}

fn migrate_history_file(root: &Path) -> Result<bool, String> {
    let Some(legacy) = root.parent().map(|parent| parent.join("history.json")) else {
        return Ok(false);
    };
    if !legacy.exists() {
        return Ok(false);
    }
    if root.exists() {
        let mut entries = fs::read_dir(root).map_err(|error| error.to_string())?;
        if entries.next().is_some() {
            return Ok(false);
        }
    }
    let file = json::load(&legacy).ok_or_else(|| "旧历史文件无法解析".to_string())?;
    let today = view::today();
    for history in file.providers {
        let dir = provider_dir(root, &history.provider_id);
        let (hot, cold) = split_window(&history, today);
        archive::upsert(&dir, &cold)?;
        recent::write(&dir, &hot)?;
    }
    let target = legacy.with_extension("json.migrated");
    if !target.exists() {
        let _ = fs::rename(&legacy, target);
    }
    Ok(true)
}

fn migrate_archives(root: &Path) -> Result<bool, String> {
    let Ok(entries) = fs::read_dir(root) else {
        return Ok(false);
    };
    let mut migrated = false;
    for entry in entries.filter_map(|entry| entry.ok()) {
        let path = entry.path();
        if path.is_dir() {
            migrated |= archive::migrate_legacy(&path)?;
        }
    }
    Ok(migrated)
}
