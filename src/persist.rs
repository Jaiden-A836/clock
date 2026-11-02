//! Load and save alarms to disk.

use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::model::Alarm;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PersistedState {
    pub alarms: Vec<Alarm>,
    #[serde(default)]
    pub next_id: u64,
}

pub fn config_path() -> Result<PathBuf> {
    let dir = dirs::config_dir()
        .context("could not resolve config directory")?
        .join("clock");
    Ok(dir.join("state.json"))
}

pub fn load() -> Result<PersistedState> {
    let path = config_path()?;
    if !path.exists() {
        return Ok(PersistedState::default());
    }
    let data = fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
    let state: PersistedState =
        serde_json::from_str(&data).with_context(|| format!("parse {}", path.display()))?;
    Ok(state)
}

pub fn save(state: &PersistedState) -> Result<()> {
    let path = config_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).with_context(|| format!("create {}", parent.display()))?;
    }
    let data = serde_json::to_string_pretty(state)?;
    fs::write(&path, data).with_context(|| format!("write {}", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Alarm, Recurrence};

    #[test]
    fn roundtrip_alarms() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.json");
        let state = PersistedState {
            alarms: vec![Alarm {
                id: 1,
                label: "Wake".into(),
                hour: 7,
                minute: 0,
                enabled: true,
                recurrence: Recurrence::Daily,
                last_fired: None,
            }],
            next_id: 2,
        };
        let data = serde_json::to_string_pretty(&state).unwrap();
        fs::write(&path, data).unwrap();
        let raw = fs::read_to_string(&path).unwrap();
        let back: PersistedState = serde_json::from_str(&raw).unwrap();
        assert_eq!(back.alarms.len(), 1);
        assert_eq!(back.alarms[0].label, "Wake");
    }
}
