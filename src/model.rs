//! Alarm, timer, and stopwatch domain types.

use std::time::Duration;

use chrono::{Datelike, Local, NaiveDate, Weekday};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Recurrence {
    Once,
    Daily,
    Weekdays,
    Weekends,
    Weekly,
}

impl Recurrence {
    pub fn label(self) -> &'static str {
        match self {
            Recurrence::Once => "Once",
            Recurrence::Daily => "Daily",
            Recurrence::Weekdays => "Weekdays",
            Recurrence::Weekends => "Weekends",
            Recurrence::Weekly => "Weekly",
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Recurrence::Once => Recurrence::Daily,
            Recurrence::Daily => Recurrence::Weekdays,
            Recurrence::Weekdays => Recurrence::Weekends,
            Recurrence::Weekends => Recurrence::Weekly,
            Recurrence::Weekly => Recurrence::Once,
        }
    }

    pub fn matches_today(self, date: NaiveDate) -> bool {
        let wd = date.weekday();
        match self {
            Recurrence::Once | Recurrence::Daily => true,
            Recurrence::Weekdays => matches!(
                wd,
                Weekday::Mon | Weekday::Tue | Weekday::Wed | Weekday::Thu | Weekday::Fri
            ),
            Recurrence::Weekends => matches!(wd, Weekday::Sat | Weekday::Sun),
            Recurrence::Weekly => true,
        }
    }
}

pub fn weekday_short(wd: Weekday) -> &'static str {
    match wd {
        Weekday::Mon => "Mon",
        Weekday::Tue => "Tue",
        Weekday::Wed => "Wed",
        Weekday::Thu => "Thu",
        Weekday::Fri => "Fri",
        Weekday::Sat => "Sat",
        Weekday::Sun => "Sun",
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Alarm {
    pub id: u64,
    pub label: String,
    pub hour: u8,
    pub minute: u8,
    pub enabled: bool,
    pub recurrence: Recurrence,
    /// Weekday for [`Recurrence::Weekly`] (defaults to Monday for older saves).
    #[serde(default)]
    pub weekly_on: Option<Weekday>,
    /// Last calendar day this alarm fired (avoids double-trigger within a minute).
    #[serde(default)]
    pub last_fired: Option<NaiveDate>,
}

impl Alarm {
    pub fn time_label(&self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }

    pub fn recurrence_label(&self) -> String {
        match self.recurrence {
            Recurrence::Weekly => {
                let wd = self.weekly_on.unwrap_or(Weekday::Mon);
                format!("Weekly ({})", weekday_short(wd))
            }
            r => r.label().to_string(),
        }
    }

    pub fn matches_schedule(&self, date: NaiveDate) -> bool {
        match self.recurrence {
            Recurrence::Weekly => date.weekday() == self.weekly_on.unwrap_or(Weekday::Mon),
            r => r.matches_today(date),
        }
    }

    pub fn should_fire_now(&self, now: chrono::DateTime<Local>) -> bool {
        if !self.enabled {
            return false;
        }
        let date = now.date_naive();
        if self.last_fired == Some(date) {
            return false;
        }
        if !self.matches_schedule(date) {
            return false;
        }
        now.hour() as u8 == self.hour && now.minute() as u8 == self.minute && now.second() < 2
    }

    pub fn mark_fired(&mut self, date: NaiveDate) {
        self.last_fired = Some(date);
        if self.recurrence == Recurrence::Once {
            self.enabled = false;
        }
    }
}

use chrono::Timelike;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimerState {
    Idle,
    Running,
    Paused,
    Finished,
}

#[derive(Debug, Clone)]
pub struct Timer {
    pub id: u64,
    pub label: String,
    pub total: Duration,
    pub remaining: Duration,
    pub state: TimerState,
    pub alert_pending: bool,
}

impl Timer {
    pub fn new(id: u64, label: String, total: Duration) -> Self {
        Timer {
            id,
            label,
            total,
            remaining: total,
            state: TimerState::Idle,
            alert_pending: false,
        }
    }

    pub fn start(&mut self) {
        if self.state == TimerState::Finished {
            self.remaining = self.total;
        }
        self.state = TimerState::Running;
        self.alert_pending = false;
    }

    pub fn pause(&mut self) {
        if self.state == TimerState::Running {
            self.state = TimerState::Paused;
        }
    }

    pub fn reset(&mut self) {
        self.remaining = self.total;
        self.state = TimerState::Idle;
        self.alert_pending = false;
    }

    pub fn tick(&mut self, delta: Duration) -> bool {
        if self.state != TimerState::Running {
            return false;
        }
        if self.remaining <= delta {
            self.remaining = Duration::ZERO;
            self.state = TimerState::Finished;
            self.alert_pending = true;
            return true;
        }
        self.remaining -= delta;
        false
    }

    pub fn dismiss_alert(&mut self) {
        self.alert_pending = false;
    }

    /// Saved on disk; running timers are stored as paused so relaunch does not skip time.
    pub fn for_persist(&self) -> (TimerState, Duration) {
        if self.state == TimerState::Running {
            (TimerState::Paused, self.remaining)
        } else {
            (self.state, self.remaining)
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Stopwatch {
    pub running: bool,
    pub elapsed: Duration,
    /// Elapsed time at the last lap (for split times).
    lap_checkpoint: Duration,
    pub laps: Vec<Duration>,
}

impl Stopwatch {
    pub fn start_or_resume(&mut self) {
        self.running = true;
    }

    pub fn pause(&mut self) {
        self.running = false;
    }

    pub fn reset(&mut self) {
        self.running = false;
        self.elapsed = Duration::ZERO;
        self.lap_checkpoint = Duration::ZERO;
        self.laps.clear();
    }

    pub fn lap(&mut self) {
        if self.elapsed > self.lap_checkpoint {
            self.laps.push(self.elapsed - self.lap_checkpoint);
            self.lap_checkpoint = self.elapsed;
        }
    }

    pub fn tick(&mut self, delta: Duration) {
        if self.running {
            self.elapsed += delta;
        }
    }

    pub fn lap_checkpoint(&self) -> Duration {
        self.lap_checkpoint
    }

    pub fn restore(elapsed: Duration, lap_checkpoint: Duration, laps: Vec<Duration>) -> Self {
        Stopwatch {
            running: false,
            elapsed,
            lap_checkpoint,
            laps,
        }
    }
}

pub fn parse_duration_hms(s: &str) -> Option<Duration> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    let parts: Vec<&str> = s.split(':').collect();
    match parts.len() {
        1 => {
            let secs: u64 = parts[0].parse().ok()?;
            Some(Duration::from_secs(secs))
        }
        2 => {
            let mins: u64 = parts[0].parse().ok()?;
            let secs: u64 = parts[1].parse().ok()?;
            if secs >= 60 {
                return None;
            }
            Some(Duration::from_secs(mins * 60 + secs))
        }
        3 => {
            let hrs: u64 = parts[0].parse().ok()?;
            let mins: u64 = parts[1].parse().ok()?;
            let secs: u64 = parts[2].parse().ok()?;
            if mins >= 60 || secs >= 60 {
                return None;
            }
            Some(Duration::from_secs(hrs * 3600 + mins * 60 + secs))
        }
        _ => None,
    }
}

pub fn parse_time_hm(s: &str) -> Option<(u8, u8)> {
    let s = s.trim();
    let (h, m) = s.split_once(':')?;
    let hour: u8 = h.parse().ok()?;
    let minute: u8 = m.parse().ok()?;
    if hour > 23 || minute > 59 {
        return None;
    }
    Some((hour, minute))
}

pub fn format_duration(d: Duration) -> String {
    let total = d.as_secs();
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{h:02}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_duration_variants() {
        assert_eq!(parse_duration_hms("90"), Some(Duration::from_secs(90)));
        assert_eq!(parse_duration_hms("5:30"), Some(Duration::from_secs(330)));
        assert_eq!(
            parse_duration_hms("1:02:03"),
            Some(Duration::from_secs(3723))
        );
        assert!(parse_duration_hms("1:99").is_none());
    }

    #[test]
    fn parse_time_validates() {
        assert_eq!(parse_time_hm("07:30"), Some((7, 30)));
        assert!(parse_time_hm("25:00").is_none());
    }

    #[test]
    fn timer_counts_down() {
        let mut t = Timer::new(1, "x".into(), Duration::from_secs(2));
        t.start();
        assert!(!t.tick(Duration::from_secs(1)));
        assert!(t.tick(Duration::from_secs(1)));
        assert_eq!(t.state, TimerState::Finished);
    }

    #[test]
    fn stopwatch_lap_is_split() {
        let mut sw = Stopwatch::default();
        sw.elapsed = Duration::from_secs(10);
        sw.lap();
        sw.elapsed = Duration::from_secs(25);
        sw.lap();
        assert_eq!(
            sw.laps,
            vec![Duration::from_secs(10), Duration::from_secs(15)]
        );
    }

    #[test]
    fn weekly_matches_stored_day() {
        let a = Alarm {
            id: 1,
            label: "x".into(),
            hour: 9,
            minute: 0,
            enabled: true,
            recurrence: Recurrence::Weekly,
            weekly_on: Some(Weekday::Wed),
            last_fired: None,
        };
        let wed = NaiveDate::from_ymd_opt(2026, 11, 4).unwrap();
        let thu = NaiveDate::from_ymd_opt(2026, 11, 5).unwrap();
        assert!(a.matches_schedule(wed));
        assert!(!a.matches_schedule(thu));
        assert_eq!(a.recurrence_label(), "Weekly (Wed)");
    }

    #[test]
    fn recurrence_weekdays() {
        let mon = NaiveDate::from_ymd_opt(2026, 11, 2).unwrap();
        assert!(Recurrence::Weekdays.matches_today(mon));
        let sun = NaiveDate::from_ymd_opt(2026, 11, 1).unwrap();
        assert!(!Recurrence::Weekdays.matches_today(sun));
    }
}
