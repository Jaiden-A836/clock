//! Application state and event loop.

use std::time::{Duration, Instant};

use anyhow::Result;
use chrono::Local;
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event, KeyEventKind};

use crate::input::Field;
use crate::model::{
    Alarm, Recurrence, Stopwatch, Timer, TimerState, parse_duration_hms, parse_time_hm,
};
use crate::notify;
use crate::persist::{self, PersistedState};
use crate::ui::{self, Hits};

mod actions;
mod keys;
mod mouse;
mod tick;

const TICK: Duration = Duration::from_millis(100);
const STATUS_TTL: Duration = Duration::from_secs(4);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Clock,
    Alarms,
    Timers,
    Stopwatch,
}

impl Section {
    pub const ALL: [Section; 4] = [
        Section::Clock,
        Section::Alarms,
        Section::Timers,
        Section::Stopwatch,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Section::Clock => "Clock",
            Section::Alarms => "Alarms",
            Section::Timers => "Timers",
            Section::Stopwatch => "Stopwatch",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Section::Clock => "◷",
            Section::Alarms => "⏰",
            Section::Timers => "⏳",
            Section::Stopwatch => "⏱",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Section::Clock => Section::Alarms,
            Section::Alarms => Section::Timers,
            Section::Timers => Section::Stopwatch,
            Section::Stopwatch => Section::Clock,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Section::Clock => Section::Stopwatch,
            Section::Alarms => Section::Clock,
            Section::Timers => Section::Alarms,
            Section::Stopwatch => Section::Timers,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Overlay {
    None,
    Help,
    ConfirmDelete {
        alarm_id: Option<u64>,
        timer_id: Option<u64>,
    },
    AlarmForm {
        edit: Option<u64>,
    },
    TimerForm,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusKind {
    Info,
    Ok,
    Warn,
    Err,
}

pub struct Status {
    pub kind: StatusKind,
    pub text: String,
    pub at: Instant,
}

pub struct App {
    pub section: Section,
    pub overlay: Overlay,
    pub sidebar_sel: usize,
    pub list_sel: usize,
    pub alarms: Vec<Alarm>,
    pub timers: Vec<Timer>,
    pub stopwatch: Stopwatch,
    next_id: u64,
    pub status: Option<Status>,
    pub dirty_persist: bool,
    last_tick: Instant,
    pub form_label: Field,
    pub form_time: Field,
    pub form_recurrence: Recurrence,
    pub form_weekly_on: Option<chrono::Weekday>,
    pub form_field: u8,
    clock_second: u8,
    last_runtime_persist: Instant,
    hits: Hits,
}

impl App {
    pub fn new() -> Result<Self> {
        let (state, load_err) = match persist::load() {
            Ok(s) => (s, None),
            Err(e) => (PersistedState::default(), Some(e.to_string())),
        };
        let next_id = state.next_id.max(1);
        let now = Local::now();
        let mut app = App {
            section: Section::Clock,
            overlay: Overlay::None,
            sidebar_sel: 0,
            list_sel: 0,
            alarms: state.alarms,
            timers: PersistedState::timers_into(state.timers),
            stopwatch: state.stopwatch.into(),
            next_id,
            status: None,
            dirty_persist: false,
            last_tick: Instant::now(),
            form_label: Field::new(""),
            form_time: Field::new("07:00"),
            form_recurrence: Recurrence::Daily,
            form_weekly_on: None,
            form_field: 0,
            clock_second: now.second() as u8,
            last_runtime_persist: Instant::now(),
            hits: Hits::default(),
        };
        if let Some(msg) = load_err {
            app.set_status(
                StatusKind::Warn,
                format!("Could not load saved alarms: {msg}"),
            );
        }
        Ok(app)
    }

    pub fn alloc_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id = id.saturating_add(1);
        id
    }

    pub fn set_status(&mut self, kind: StatusKind, text: impl Into<String>) {
        self.status = Some(Status {
            kind,
            text: text.into(),
            at: Instant::now(),
        });
    }

    pub fn flush_status(&mut self) {
        if let Some(s) = &self.status {
            if s.at.elapsed() > STATUS_TTL {
                self.status = None;
            }
        }
    }

    pub fn mark_persist(&mut self) {
        self.dirty_persist = true;
    }

    fn snapshot(&self) -> PersistedState {
        PersistedState {
            alarms: self.alarms.clone(),
            timers: PersistedState::timers_from(&self.timers),
            stopwatch: (&self.stopwatch).into(),
            next_id: self.next_id,
        }
    }

    pub fn save_if_needed(&mut self) -> Result<()> {
        if !self.dirty_persist {
            return Ok(());
        }
        persist::save(&self.snapshot())?;
        self.dirty_persist = false;
        Ok(())
    }

    pub fn persist_runtime_if_due(&mut self) {
        let active =
            self.stopwatch.running || self.timers.iter().any(|t| t.state == TimerState::Running);
        if !active {
            return;
        }
        if self.last_runtime_persist.elapsed() < Duration::from_secs(2) {
            return;
        }
        self.last_runtime_persist = Instant::now();
        self.dirty_persist = true;
    }

    pub fn run(&mut self, term: &mut DefaultTerminal) -> Result<()> {
        let mut needs_redraw = true;
        loop {
            if crate::stop_requested() {
                break;
            }
            self.flush_status();
            if tick::advance(self) {
                needs_redraw = true;
                self.persist_runtime_if_due();
            }
            let sec = Local::now().second() as u8;
            if sec != self.clock_second {
                self.clock_second = sec;
                needs_redraw = true;
            }
            if needs_redraw {
                term.draw(|f| {
                    self.hits = ui::draw(f, self);
                })?;
                needs_redraw = false;
            }
            self.save_if_needed()?;
            if event::poll(TICK)? {
                match event::read()? {
                    Event::Key(k) if k.kind == KeyEventKind::Press => {
                        self.on_key(k);
                        needs_redraw = true;
                    }
                    Event::Mouse(m) => {
                        self.on_mouse(m);
                        needs_redraw = true;
                    }
                    Event::Resize(_, _) => needs_redraw = true,
                    _ => {}
                }
            }
        }
        self.mark_persist();
        self.save_if_needed()?;
        Ok(())
    }

    pub fn list_len(&self) -> usize {
        match self.section {
            Section::Clock => self.alarms.iter().filter(|a| a.enabled).count(),
            Section::Alarms => self.alarms.len(),
            Section::Timers => self.timers.len(),
            Section::Stopwatch => self.stopwatch.laps.len(),
        }
    }

    pub fn clamp_list_sel(&mut self) {
        let len = self.list_len();
        if len == 0 {
            self.list_sel = 0;
        } else if self.list_sel >= len {
            self.list_sel = len - 1;
        }
    }

    pub fn open_alarm_form(&mut self, edit: Option<u64>) {
        if let Some(id) = edit {
            if let Some(a) = self.alarms.iter().find(|a| a.id == id) {
                self.form_label = Field::new(&a.label);
                self.form_time = Field::new(&a.time_label());
                self.form_recurrence = a.recurrence;
                self.form_weekly_on = a.weekly_on;
            }
        } else {
            self.form_label = Field::new("");
            self.form_time = Field::new("07:00");
            self.form_recurrence = Recurrence::Daily;
            self.form_weekly_on = None;
        }
        self.form_field = 0;
        self.overlay = Overlay::AlarmForm { edit };
    }

    pub fn submit_alarm_form(&mut self) {
        let Some((hour, minute)) = parse_time_hm(&self.form_time.text()) else {
            self.set_status(StatusKind::Err, "Time must be HH:MM (24h)");
            return;
        };
        let label = self.form_label.text();
        let label = if label.is_empty() {
            "Alarm".to_string()
        } else {
            label
        };
        let weekly_on = if self.form_recurrence == Recurrence::Weekly {
            Some(
                self.form_weekly_on
                    .unwrap_or_else(|| Local::now().weekday()),
            )
        } else {
            None
        };
        if let Overlay::AlarmForm { edit } = &self.overlay {
            if let Some(id) = edit {
                if let Some(a) = self.alarms.iter_mut().find(|a| a.id == *id) {
                    a.label = label;
                    a.hour = hour;
                    a.minute = minute;
                    a.recurrence = self.form_recurrence;
                    a.weekly_on = weekly_on;
                    self.set_status(StatusKind::Ok, "Alarm updated");
                }
            } else {
                let id = self.alloc_id();
                self.alarms.push(Alarm {
                    id,
                    label,
                    hour,
                    minute,
                    enabled: true,
                    recurrence: self.form_recurrence,
                    weekly_on,
                    last_fired: None,
                });
                self.set_status(StatusKind::Ok, "Alarm created");
            }
            self.mark_persist();
        }
        self.overlay = Overlay::None;
    }

    pub fn open_timer_form(&mut self) {
        self.form_label = Field::new("");
        self.form_time = Field::new("5:00");
        self.form_field = 0;
        self.overlay = Overlay::TimerForm;
    }

    pub fn submit_timer_form(&mut self) {
        let Some(dur) = parse_duration_hms(&self.form_time.text()) else {
            self.set_status(StatusKind::Err, "Duration: seconds, M:SS, or H:MM:SS");
            return;
        };
        if dur.is_zero() {
            self.set_status(StatusKind::Err, "Duration must be greater than zero");
            return;
        }
        let label = self.form_label.text();
        let label = if label.is_empty() {
            format!("Timer {}", self.timers.len() + 1)
        } else {
            label
        };
        let id = self.alloc_id();
        self.timers.push(Timer::new(id, label, dur));
        self.set_status(StatusKind::Ok, "Timer added");
        self.mark_persist();
        self.overlay = Overlay::None;
    }

    pub fn fire_alarm(&mut self, alarm: &Alarm) {
        let msg = format!("{} at {}", alarm.label, alarm.time_label());
        notify::alert("Clock alarm", &msg);
        self.set_status(StatusKind::Warn, msg);
    }

    pub fn fire_timer(&mut self, timer: &Timer) {
        let msg = format!("{} finished", timer.label);
        notify::alert("Clock timer", &msg);
        self.set_status(StatusKind::Warn, msg);
    }

    pub fn selected_alarm_id(&self) -> Option<u64> {
        if self.section != Section::Alarms {
            return None;
        }
        self.alarms.get(self.list_sel).map(|a| a.id)
    }

    pub fn selected_timer_id(&self) -> Option<u64> {
        if self.section != Section::Timers {
            return None;
        }
        self.timers.get(self.list_sel).map(|t| t.id)
    }

    pub fn toggle_alarm_enabled(&mut self) {
        if let Some(id) = self.selected_alarm_id() {
            if let Some(a) = self.alarms.iter_mut().find(|a| a.id == id) {
                a.enabled = !a.enabled;
                self.mark_persist();
            }
        }
    }

    pub fn delete_selected_alarm(&mut self) {
        if let Some(id) = self.selected_alarm_id() {
            self.alarms.retain(|a| a.id != id);
            self.mark_persist();
            self.clamp_list_sel();
            self.set_status(StatusKind::Ok, "Alarm deleted");
        }
    }

    pub fn delete_selected_timer(&mut self) {
        if let Some(id) = self.selected_timer_id() {
            self.timers.retain(|t| t.id != id);
            self.clamp_list_sel();
            self.set_status(StatusKind::Ok, "Timer deleted");
            self.mark_persist();
        }
    }

    pub fn timer_action_start_pause(&mut self) {
        if let Some(id) = self.selected_timer_id() {
            if let Some(t) = self.timers.iter_mut().find(|t| t.id == id) {
                match t.state {
                    TimerState::Running => t.pause(),
                    TimerState::Idle | TimerState::Paused | TimerState::Finished => t.start(),
                }
                self.mark_persist();
            }
        }
    }

    pub fn timer_action_reset(&mut self) {
        if let Some(id) = self.selected_timer_id() {
            if let Some(t) = self.timers.iter_mut().find(|t| t.id == id) {
                t.reset();
                self.mark_persist();
            }
        }
    }

    pub fn dismiss_timer_alerts(&mut self) {
        for t in &mut self.timers {
            if t.alert_pending {
                t.dismiss_alert();
            }
        }
    }

    pub fn next_alarm_summary(&self) -> String {
        let now = Local::now();
        let mut best: Option<(i64, &Alarm)> = None;
        for a in &self.alarms {
            if !a.enabled {
                continue;
            }
            let mins = a.hour as i64 * 60 + a.minute as i64;
            let now_mins = now.hour() as i64 * 60 + now.minute() as i64;
            let delta = if mins >= now_mins {
                mins - now_mins
            } else {
                mins + 24 * 60 - now_mins
            };
            if best.map(|(d, _)| delta < d).unwrap_or(true) {
                best = Some((delta, a));
            }
        }
        best.map(|(_, a)| format!("Next: {} ({})", a.time_label(), a.label))
            .unwrap_or_else(|| "No enabled alarms".into())
    }
}

use chrono::{Datelike, Timelike};
