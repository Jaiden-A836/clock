//! Time-based updates for alarms, timers, and stopwatch.

use std::time::{Duration, Instant};

use chrono::Local;

use super::App;

pub fn advance(app: &mut App) -> bool {
    let now = Instant::now();
    let delta = now.duration_since(app.last_tick);
    if delta < Duration::from_millis(50) {
        return false;
    }
    app.last_tick = now;

    app.stopwatch.tick(delta);

    let mut fired_timer_ids = Vec::new();
    for t in &mut app.timers {
        if t.tick(delta) {
            fired_timer_ids.push(t.id);
        }
    }
    for id in fired_timer_ids {
        if let Some(t) = app.timers.iter().find(|t| t.id == id) {
            let t = t.clone();
            app.fire_timer(&t);
        }
        app.mark_persist();
    }

    let local = Local::now();
    let date = local.date_naive();
    let mut fired: Vec<u64> = Vec::new();
    for a in &app.alarms {
        if a.should_fire_now(local) {
            fired.push(a.id);
        }
    }
    for id in fired {
        if let Some(a) = app.alarms.iter().find(|a| a.id == id) {
            let snap = a.clone();
            app.fire_alarm(&snap);
        }
        if let Some(a) = app.alarms.iter_mut().find(|a| a.id == id) {
            a.mark_fired(date);
            app.mark_persist();
        }
    }
    true
}
