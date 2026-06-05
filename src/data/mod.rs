pub mod substance;
pub mod journal;
pub mod timestamp_serde;

pub use substance::*;
pub use journal::*;

use anyhow::Result;
use std::fs;
use std::path::Path;

pub fn load_substances<P: AsRef<Path>>(path: P) -> Result<SubstanceFile> {
    let content = fs::read_to_string(path)?;
    let data: SubstanceFile = serde_json::from_str(&content)?;
    Ok(data)
}

pub fn load_journal<P: AsRef<Path>>(path: P) -> Result<JournalData> {
    if !path.as_ref().exists() {
        return Ok(JournalData::new());
    }
    let content = fs::read_to_string(path)?;
    let data: JournalData = serde_json::from_str(&content)?;
    Ok(data)
}

pub fn save_journal<P: AsRef<Path>>(path: P, data: &JournalData) -> Result<()> {
    let content = serde_json::to_string_pretty(data)?;
    fs::write(path, content)?;
    Ok(())
}
