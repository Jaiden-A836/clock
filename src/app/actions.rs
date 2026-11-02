//! Shared list navigation and delete prompts for keys and mouse.

use super::{App, Overlay, Section};

pub(super) fn keys_move_list(app: &mut App, delta: i32) {
    if app.section == Section::Clock {
        return;
    }
    let len = app.list_len();
    if len == 0 {
        return;
    }
    let sel = app.list_sel as i32 + delta;
    app.list_sel = sel.clamp(0, len as i32 - 1) as usize;
}

pub(super) fn keys_action_delete(app: &mut App) {
    match app.section {
        Section::Alarms if app.selected_alarm_id().is_some() => {
            app.overlay = Overlay::ConfirmDelete {
                alarm_id: app.selected_alarm_id(),
                timer_id: None,
            };
        }
        Section::Timers if app.selected_timer_id().is_some() => {
            app.overlay = Overlay::ConfirmDelete {
                alarm_id: None,
                timer_id: app.selected_timer_id(),
            };
        }
        _ => {}
    }
}
