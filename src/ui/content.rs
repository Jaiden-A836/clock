//! Main content area per section.

use chrono::Local;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};

use crate::app::{App, Section};
use crate::model::{TimerState, format_duration};

use super::theme::*;
use super::{Hits, clear_rect, row_style, truncate};

pub fn draw(f: &mut Frame<'_>, app: &App, area: Rect, hits: &mut Hits) {
    hits.content = area;
    hits.list_rows.clear();
    hits.buttons.clear();
    let block = Block::new()
        .borders(Borders::ALL)
        .border_style(Style::new().fg(border()))
        .style(Style::new().bg(surface()));
    let inner = block.inner(area);
    f.render_widget(block, area);
    match app.section {
        Section::Clock => draw_clock(f, app, inner, hits),
        Section::Alarms => draw_alarms(f, app, inner, hits),
        Section::Timers => draw_timers(f, app, inner, hits),
        Section::Stopwatch => draw_stopwatch(f, app, inner, hits),
    }
}

fn draw_clock(f: &mut Frame<'_>, app: &App, area: Rect, hits: &mut Hits) {
    let now = Local::now();
    let time = now.format("%H:%M:%S").to_string();
    let date = now.format("%A, %B %-d, %Y").to_string();
    let [top, mid, bot] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(1),
        Constraint::Min(1),
    ])
    .areas(area);
    let time_line = Line::from(Span::styled(
        time,
        Style::new().fg(accent()).add_modifier(Modifier::BOLD),
    ));
    f.render_widget(
        Paragraph::new(time_line).alignment(ratatui::layout::Alignment::Center),
        top,
    );
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            date,
            Style::new().fg(text_primary()),
        )))
        .alignment(ratatui::layout::Alignment::Center),
        mid,
    );
    let summary = app.next_alarm_summary();
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(summary, Style::new().fg(muted())))),
        bot,
    );
    let _ = hits;
}

fn draw_alarms(f: &mut Frame<'_>, app: &App, area: Rect, hits: &mut Hits) {
    let [toolbar, list] = Layout::vertical([Constraint::Length(1), Constraint::Min(1)]).areas(area);
    draw_toolbar(
        f,
        toolbar,
        hits,
        &[
            ("alarm_new", "+ New"),
            ("alarm_edit", "Edit"),
            ("alarm_toggle", "Toggle"),
            ("alarm_delete", "Delete"),
        ],
    );
    if app.alarms.is_empty() {
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                "No alarms — press n or + New",
                Style::new().fg(muted()),
            ))),
            list,
        );
        return;
    }
    let mut lines = Vec::new();
    for (i, a) in app.alarms.iter().enumerate() {
        let y = list.y + lines.len() as u16;
        hits.list_rows
            .push((i, Rect::new(list.x, y, list.width, 1)));
        let sel = i == app.list_sel;
        let en = if a.enabled { "●" } else { "○" };
        let en_fg = if a.enabled { ok() } else { muted() };
        let body = format!(
            " {:>5}  {}  {}",
            a.time_label(),
            a.recurrence.label(),
            a.label
        );
        lines.push(Line::from(vec![
            Span::styled(en, Style::new().fg(en_fg)),
            Span::styled(
                truncate(&body, list.width as usize),
                if sel {
                    row_style(true)
                } else {
                    Style::new().fg(text_primary())
                },
            ),
        ]));
    }
    f.render_widget(Paragraph::new(lines), list);
}

fn draw_timers(f: &mut Frame<'_>, app: &App, area: Rect, hits: &mut Hits) {
    let [toolbar, list] = Layout::vertical([Constraint::Length(1), Constraint::Min(1)]).areas(area);
    draw_toolbar(
        f,
        toolbar,
        hits,
        &[
            ("timer_new", "+ New"),
            ("timer_start", "Start/Pause"),
            ("timer_reset", "Reset"),
            ("timer_delete", "Delete"),
        ],
    );
    if app.timers.is_empty() {
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                "No timers — press n or + New",
                Style::new().fg(muted()),
            ))),
            list,
        );
        return;
    }
    let mut lines = Vec::new();
    for (i, t) in app.timers.iter().enumerate() {
        let y = list.y + lines.len() as u16;
        hits.list_rows
            .push((i, Rect::new(list.x, y, list.width, 1)));
        let sel = i == app.list_sel;
        let state = match t.state {
            TimerState::Running => "▶",
            TimerState::Paused => "⏸",
            TimerState::Finished => "!",
            TimerState::Idle => "·",
        };
        let rem = format_duration(t.remaining);
        let text = format!("{state} {rem}  {}", t.label);
        lines.push(Line::from(Span::styled(
            truncate(&text, list.width as usize),
            if sel {
                row_style(true)
            } else {
                Style::new().fg(text_primary())
            },
        )));
    }
    f.render_widget(Paragraph::new(lines), list);
}

fn draw_stopwatch(f: &mut Frame<'_>, app: &App, area: Rect, hits: &mut Hits) {
    let [toolbar, time_row, laps] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(3),
        Constraint::Min(1),
    ])
    .areas(area);
    draw_toolbar(
        f,
        toolbar,
        hits,
        &[
            ("sw_start", "Start/Pause"),
            ("sw_lap", "Lap"),
            ("sw_reset", "Reset"),
        ],
    );
    let elapsed = format_duration(app.stopwatch.elapsed);
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            elapsed,
            Style::new().fg(accent()).add_modifier(Modifier::BOLD),
        )))
        .alignment(ratatui::layout::Alignment::Center),
        time_row,
    );
    if app.stopwatch.laps.is_empty() {
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                "Lap times appear here (l)",
                Style::new().fg(muted()),
            ))),
            laps,
        );
        return;
    }
    let mut lines = Vec::new();
    for (i, lap) in app.stopwatch.laps.iter().enumerate().rev() {
        let y = laps.y + lines.len() as u16;
        hits.list_rows
            .push((i, Rect::new(laps.x, y, laps.width, 1)));
        let n = app.stopwatch.laps.len() - i;
        lines.push(Line::from(Span::styled(
            format!("Lap {n}: {}", format_duration(*lap)),
            Style::new().fg(text_primary()),
        )));
    }
    f.render_widget(Paragraph::new(lines), laps);
}

fn draw_toolbar(f: &mut Frame<'_>, area: Rect, hits: &mut Hits, labels: &[(&str, &str)]) {
    let mut x = area.x;
    for (tag, label) in labels {
        let w = (label.len() as u16 + 2).min(area.width.saturating_sub(x - area.x));
        if w == 0 {
            break;
        }
        let rect = Rect::new(x, area.y, w, 1);
        hits.buttons.push(((*tag).to_string(), rect));
        clear_rect(f, rect);
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                format!(" {label} "),
                emphasis_style(),
            ))),
            rect,
        );
        x += w + 1;
    }
}

use ratatui::Frame;
