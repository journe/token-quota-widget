use super::super::json;
use super::super::model::{HistoryFile, ProviderHistory};
use super::super::store::HISTORY_VERSION;
use std::fs;
use std::io::Write;
use std::path::Path;

pub(super) const FILE: &str = "recent.json";

pub(super) fn read(dir: &Path) -> Option<ProviderHistory> {
    json::load(&dir.join(FILE))?.providers.into_iter().next()
}

pub(super) fn write(dir: &Path, history: &ProviderHistory) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|error| error.to_string())?;
    let file = HistoryFile {
        version: HISTORY_VERSION,
        providers: vec![history.clone()],
    };
    let text = json::to_pretty(&file);
    let temp = dir.join("recent.json.tmp");
    let mut handle = fs::File::create(&temp).map_err(|error| error.to_string())?;
    handle
        .write_all(text.as_bytes())
        .map_err(|error| error.to_string())?;
    handle.sync_all().map_err(|error| error.to_string())?;
    fs::rename(&temp, dir.join(FILE)).map_err(|error| error.to_string())
}
