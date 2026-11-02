//! Load and save alarms, timers, and stopwatch to disk.

use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::model::{Alarm, Stopwatch, Timer, TimerState};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedTimer {
    pub id: u64,
    pub label: String,
    pub total_secs: u64,
    pub remaining_secs: u64,
    pub state: TimerState,
    #[serde(default)]
    pub alert_pending: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PersistedStopwatch {
    #[serde(default)]
    pub elapsed_secs: u64,
    #[serde(default)]
    pub lap_checkpoint_secs: u64,
    #[serde(default)]
    pub laps_secs: Vec<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PersistedState {
    pub alarms: Vec<Alarm>,
    #[serde(default)]
    pub timers: Vec<PersistedTimer>,
    #[serde(default)]
    pub stopwatch: PersistedStopwatch,
    #[serde(default)]
    pub next_id: u64,
}

impl PersistedState {
    pub fn timers_from(timers: &[Timer]) -> Vec<PersistedTimer> {
        timers.iter().map(PersistedTimer::from).collect()
    }

    pub fn timers_into(persisted: Vec<PersistedTimer>) -> Vec<Timer> {
        persisted.into_iter().map(Timer::from).collect()
    }
}

impl From<&Timer> for PersistedTimer {
    fn from(t: &Timer) -> Self {
        let (state, remaining) = t.for_persist();
        PersistedTimer {
            id: t.id,
            label: t.label.clone(),
            total_secs: t.total.as_secs(),
            remaining_secs: remaining.as_secs(),
            state,
            alert_pending: t.alert_pending,
        }
    }
}

impl From<PersistedTimer> for Timer {
    fn from(p: PersistedTimer) -> Self {
        let total = Duration::from_secs(p.total_secs);
        let remaining = Duration::from_secs(p.remaining_secs.min(p.total_secs));
        Timer {
            id: p.id,
            label: p.label,
            total,
            remaining,
            state: p.state,
            alert_pending: p.alert_pending,
        }
    }
}

impl From<&Stopwatch> for PersistedStopwatch {
    fn from(sw: &Stopwatch) -> Self {
        PersistedStopwatch {
            elapsed_secs: sw.elapsed.as_secs(),
            lap_checkpoint_secs: sw.lap_checkpoint().as_secs(),
            laps_secs: sw.laps.iter().map(|d| d.as_secs()).collect(),
        }
    }
}

impl From<PersistedStopwatch> for Stopwatch {
    fn from(p: PersistedStopwatch) -> Self {
        Stopwatch::restore(
            Duration::from_secs(p.elapsed_secs),
            Duration::from_secs(p.lap_checkpoint_secs),
            p.laps_secs.into_iter().map(Duration::from_secs).collect(),
        )
    }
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
    use chrono::Weekday;

    #[test]
    fn roundtrip_state() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.json");
        let state = PersistedState {
            alarms: vec![Alarm {
                id: 1,
                label: "Wake".into(),
                hour: 7,
                minute: 0,
                enabled: true,
                recurrence: Recurrence::Weekly,
                weekly_on: Some(Weekday::Fri),
                last_fired: None,
            }],
            timers: vec![PersistedTimer {
                id: 2,
                label: "Tea".into(),
                total_secs: 180,
                remaining_secs: 120,
                state: TimerState::Paused,
                alert_pending: false,
            }],
            stopwatch: PersistedStopwatch {
                elapsed_secs: 42,
                lap_checkpoint_secs: 30,
                laps_secs: vec![30, 12],
            },
            next_id: 3,
        };
        let data = serde_json::to_string_pretty(&state).unwrap();
        fs::write(&path, data).unwrap();
        let back: PersistedState =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(back.alarms[0].weekly_on, Some(Weekday::Fri));
        assert_eq!(back.timers.len(), 1);
        assert_eq!(back.stopwatch.elapsed_secs, 42);
        let sw: Stopwatch = back.stopwatch.into();
        assert!(!sw.running);
        assert_eq!(sw.laps.len(), 2);
    }
}
