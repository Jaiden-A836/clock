//! Mouse hit-testing against the last frame's `Hits`.

use ratatui::crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Position;

use super::actions::{keys_action_delete, keys_move_list};
use super::{App, Overlay, Section};

impl App {
    pub(super) fn on_mouse(&mut self, m: MouseEvent) {
        let pos = Position::new(m.column, m.row);
        if self.overlay != Overlay::None {
            self.overlay_mouse(m, pos);
            return;
        }
        match m.kind {
            MouseEventKind::ScrollDown => self.scroll_list(1, pos),
            MouseEventKind::ScrollUp => self.scroll_list(-1, pos),
            MouseEventKind::Down(MouseButton::Left) => self.left_click(pos),
            _ => {}
        }
    }

    fn scroll_list(&mut self, delta: i32, pos: Position) {
        if self.section == Section::Clock {
            return;
        }
        if !self.hits.content.contains(pos) && !self.hits.sidebar.contains(pos) {
            return;
        }
        keys_move_list(self, delta);
    }

    fn left_click(&mut self, pos: Position) {
        for (i, rect) in &self.hits.header_tabs {
            if rect.contains(pos) {
                self.section = Section::ALL[*i];
                self.sidebar_sel = *i;
                self.clamp_list_sel();
                return;
            }
        }
        for (i, rect) in &self.hits.sidebar_rows {
            if rect.contains(pos) {
                self.section = Section::ALL[*i];
                self.sidebar_sel = *i;
                self.clamp_list_sel();
                return;
            }
        }
        for (i, rect) in &self.hits.list_rows {
            if rect.contains(pos) {
                self.list_sel = *i;
                return;
            }
        }
        for (_, rect) in &self.hits.buttons {
            if rect.contains(pos) {
                self.click_button(rect.x, rect.y);
                return;
            }
        }
        if self.hits.status_quit.contains(pos) {
            crate::request_stop();
        }
        if self.hits.status_help.contains(pos) {
            self.overlay = Overlay::Help;
        }
    }

    fn click_button(&mut self, x: u16, y: u16) {
        let tag = self.hits.button_at(x, y);
        match tag.as_str() {
            "alarm_new" => self.open_alarm_form(None),
            "alarm_edit" => {
                if let Some(id) = self.selected_alarm_id() {
                    self.open_alarm_form(Some(id));
                }
            }
            "alarm_toggle" => self.toggle_alarm_enabled(),
            "alarm_delete" => keys_action_delete(self),
            "timer_new" => self.open_timer_form(),
            "timer_start" => self.timer_action_start_pause(),
            "timer_reset" => self.timer_action_reset(),
            "timer_delete" => keys_action_delete(self),
            "sw_start" => {
                if self.stopwatch.running {
                    self.stopwatch.pause();
                } else {
                    self.stopwatch.start_or_resume();
                }
                self.mark_persist();
            }
            "sw_reset" => {
                self.stopwatch.reset();
                self.mark_persist();
            }
            "sw_lap" => {
                self.stopwatch.lap();
                self.mark_persist();
            }
            _ => {}
        }
    }

    fn overlay_mouse(&mut self, m: MouseEvent, pos: Position) {
        if m.kind != MouseEventKind::Down(MouseButton::Left) {
            return;
        }
        if self.hits.overlay_confirm_yes.contains(pos) {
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
        } else if self.hits.overlay_confirm_no.contains(pos) {
            self.overlay = Overlay::None;
        } else if self.hits.overlay.contains(pos) {
            // absorb clicks on dialog body
        } else {
            self.overlay = Overlay::None;
            self.dismiss_timer_alerts();
        }
    }
}
