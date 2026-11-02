//! Keyboard handling.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::actions::{keys_action_delete, keys_move_list};
use super::{App, Overlay, Section, StatusKind};
use crate::model::Recurrence;
use chrono::{Datelike, Local};

impl App {
    pub(super) fn on_key(&mut self, k: KeyEvent) {
        if k.modifiers.contains(KeyModifiers::CONTROL) && k.code == KeyCode::Char('c') {
            crate::request_stop();
            return;
        }

        if self.overlay != Overlay::None {
            self.on_key_overlay(k);
            return;
        }

        match k.code {
            KeyCode::Char('q') | KeyCode::Esc => crate::request_stop(),
            KeyCode::Char('?') | KeyCode::F(1) => self.overlay = Overlay::Help,
            KeyCode::Tab => {
                self.section = self.section.next();
                self.sidebar_sel = self.section as usize;
                self.clamp_list_sel();
            }
            KeyCode::BackTab => {
                self.section = self.section.prev();
                self.sidebar_sel = self.section as usize;
                self.clamp_list_sel();
            }
            KeyCode::Char('1') => self.go_section(Section::Clock),
            KeyCode::Char('2') => self.go_section(Section::Alarms),
            KeyCode::Char('3') => self.go_section(Section::Timers),
            KeyCode::Char('4') => self.go_section(Section::Stopwatch),
            KeyCode::Up | KeyCode::Char('k') => keys_move_list(self, -1),
            KeyCode::Down | KeyCode::Char('j') => keys_move_list(self, 1),
            KeyCode::Enter => self.action_primary(),
            KeyCode::Char('n') if self.section == Section::Alarms => self.open_alarm_form(None),
            KeyCode::Char('n') if self.section == Section::Timers => self.open_timer_form(),
            KeyCode::Char('e') if self.section == Section::Alarms => {
                if let Some(id) = self.selected_alarm_id() {
                    self.open_alarm_form(Some(id));
                }
            }
            KeyCode::Char('d') | KeyCode::Delete => keys_action_delete(self),
            KeyCode::Char(' ') => self.action_space(),
            KeyCode::Char('r') => self.action_reset(),
            KeyCode::Char('l') if self.section == Section::Stopwatch => {
                self.stopwatch.lap();
                self.mark_persist();
            }
            KeyCode::Char('t') if self.section == Section::Alarms => self.toggle_alarm_enabled(),
            _ => {}
        }
    }

    fn go_section(&mut self, s: Section) {
        self.section = s;
        self.sidebar_sel = s as usize;
        self.clamp_list_sel();
    }

    fn action_primary(&mut self) {
        match self.section {
            Section::Alarms => {
                if let Some(id) = self.selected_alarm_id() {
                    self.open_alarm_form(Some(id));
                } else {
                    self.open_alarm_form(None);
                }
            }
            Section::Timers => self.timer_action_start_pause(),
            Section::Stopwatch => {
                if self.stopwatch.running {
                    self.stopwatch.pause();
                } else {
                    self.stopwatch.start_or_resume();
                }
                self.mark_persist();
            }
            Section::Clock => {}
        }
    }

    fn action_space(&mut self) {
        match self.section {
            Section::Timers => self.timer_action_start_pause(),
            Section::Stopwatch => {
                if self.stopwatch.running {
                    self.stopwatch.pause();
                } else {
                    self.stopwatch.start_or_resume();
                }
                self.mark_persist();
            }
            Section::Alarms => self.toggle_alarm_enabled(),
            Section::Clock => {}
        }
    }

    fn action_reset(&mut self) {
        match self.section {
            Section::Timers => self.timer_action_reset(),
            Section::Stopwatch => {
                self.stopwatch.reset();
                self.mark_persist();
            }
            _ => {}
        }
    }

    fn on_key_overlay(&mut self, k: KeyEvent) {
        match &self.overlay {
            Overlay::Help => {
                if matches!(k.code, KeyCode::Esc | KeyCode::Char('?') | KeyCode::Enter) {
                    self.overlay = Overlay::None;
                }
            }
            Overlay::ConfirmDelete { .. } => match k.code {
                KeyCode::Char('y') | KeyCode::Enter => {
                    let (alarm_id, timer_id) = match &self.overlay {
                        Overlay::ConfirmDelete { alarm_id, timer_id } => (*alarm_id, *timer_id),
                        _ => (None, None),
                    };
                    if alarm_id.is_some() {
                        self.delete_selected_alarm();
                    }
                    if timer_id.is_some() {
                        self.delete_selected_timer();
                    }
                    self.overlay = Overlay::None;
                }
                KeyCode::Char('n') | KeyCode::Esc => self.overlay = Overlay::None,
                _ => {}
            },
            Overlay::AlarmForm { .. } => {
                if k.code == KeyCode::Esc {
                    self.overlay = Overlay::None;
                    return;
                }
                if k.code == KeyCode::Tab {
                    if k.modifiers.contains(KeyModifiers::SHIFT) {
                        self.cycle_form_recurrence();
                    } else {
                        self.form_field = (self.form_field + 1) % 2;
                    }
                    return;
                }
                if k.code == KeyCode::Enter {
                    self.submit_alarm_form();
                    return;
                }
                if self.form_field == 1 {
                    self.form_time.on_key(k);
                } else {
                    self.form_label.on_key(k);
                }
            }
            Overlay::TimerForm => {
                if k.code == KeyCode::Esc {
                    self.overlay = Overlay::None;
                    return;
                }
                if k.code == KeyCode::Tab {
                    self.form_field = (self.form_field + 1) % 2;
                    return;
                }
                if k.code == KeyCode::Enter {
                    self.submit_timer_form();
                    return;
                }
                if self.form_field == 1 {
                    self.form_time.on_key(k);
                } else {
                    self.form_label.on_key(k);
                }
            }
            Overlay::None => {}
        }
    }

    fn cycle_form_recurrence(&mut self) {
        self.form_recurrence = self.form_recurrence.cycle();
        if self.form_recurrence == Recurrence::Weekly {
            self.form_weekly_on
                .get_or_insert_with(|| Local::now().weekday());
        }
        let label = if self.form_recurrence == Recurrence::Weekly {
            let wd = self
                .form_weekly_on
                .unwrap_or_else(|| Local::now().weekday());
            format!("Weekly ({})", crate::model::weekday_short(wd))
        } else {
            self.form_recurrence.label().to_string()
        };
        self.set_status(StatusKind::Info, format!("Repeat: {label}"));
    }
}
