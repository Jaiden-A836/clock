//! Main content area per section.

use chrono::Local;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::{App, Section};
use crate::model::{TimerState, format_duration};

use super::theme::*;
use super::widgets;
use super::{Hits, row_style, section_block, truncate};

pub fn draw(f: &mut Frame<'_>, app: &App, area: Rect, hits: &mut Hits) {
    hits.content = area;
    hits.list_rows.clear();
    hits.buttons.clear();
    let title = app.section.label();
    let block = section_block(title);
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
    let tz = now.format("%Z").to_string();
    let big_fits = area.width >= super::big::width(&time) + 2 && area.height >= 14;
    let time_height = if big_fits { super::big::HEIGHT + 2 } else { 3 };
    let [time_area, meta, upcoming] = Layout::vertical([
        Constraint::Length(time_height),
        Constraint::Length(2),
        Constraint::Min(3),
    ])
    .areas(area);

    let time_style = Style::new().fg(accent()).add_modifier(Modifier::BOLD);
    let time_lines = if big_fits {
        let mut lines = vec![Line::from("")];
        lines.extend(super::big::lines(&time, time_style));
        lines
    } else {
        vec![Line::from(Span::styled(time, time_style))]
    };
    f.render_widget(
        Paragraph::new(time_lines).alignment(ratatui::layout::Alignment::Center),
        time_area,
    );
    f.render_widget(
        Paragraph::new(vec![
            Line::from(Span::styled(date, Style::new().fg(text_primary()))),
            Line::from(Span::styled(tz, Style::new().fg(muted()))),
        ])
        .alignment(ratatui::layout::Alignment::Center),
        meta,
    );

    let summary = app.next_alarm_summary();
    let mut lines = vec![
        Line::from(Span::styled(summary, Style::new().fg(accent()))),
        Line::from(""),
    ];
    let enabled: Vec<_> = app.alarms.iter().filter(|a| a.enabled).collect();
    if !enabled.is_empty() {
        lines.push(Line::from(Span::styled(
            "Enabled alarms",
            Style::new().fg(muted()).add_modifier(Modifier::BOLD),
        )));
        for a in enabled.iter().take(upcoming.height as usize) {
            lines.push(Line::from(format!(
                "  {:>5}  {}  {}",
                a.time_label(),
                a.recurrence_label(),
                a.label
            )));
        }
    }
    f.render_widget(Paragraph::new(lines), upcoming);
    let _ = hits;
}

fn draw_alarms(f: &mut Frame<'_>, app: &App, area: Rect, hits: &mut Hits) {
    let [toolbar, list] = Layout::vertical([Constraint::Length(1), Constraint::Min(1)]).areas(area);
    widgets::draw_toolbar(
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
                "No alarms — press n or click + New",
                Style::new().fg(muted()),
            ))),
            list,
        );
        return;
    }
    let mut lines = vec![Line::from(Span::styled(
        "    TIME   REPEAT        LABEL",
        Style::new().fg(muted()).add_modifier(Modifier::DIM),
    ))];
    for (i, a) in app.alarms.iter().enumerate() {
        let y = list.y + lines.len() as u16;
        if y >= list.bottom() {
            break;
        }
        hits.list_rows
            .push((i, Rect::new(list.x, y, list.width, 1)));
        let sel = i == app.list_sel;
        let en = if a.enabled { "●" } else { "○" };
        let en_fg = if a.enabled { ok() } else { muted() };
        let body = format!(
            " {:>5}  {:12}  {}",
            a.time_label(),
            a.recurrence_label(),
            a.label
        );
        lines.push(Line::from(vec![
            Span::styled(en, Style::new().fg(en_fg)),
            Span::styled(
                truncate(&body, list.width.saturating_sub(1) as usize),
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

fn timer_bar(remaining: std::time::Duration, total: std::time::Duration, width: usize) -> String {
    let width = width.clamp(8, 40);
    if total.is_zero() {
        return "─".repeat(width);
    }
    let pct = remaining.as_secs_f64() / total.as_secs_f64();
    let filled = ((pct * width as f64).round() as usize).min(width);
    format!("{}{}", "█".repeat(filled), "░".repeat(width - filled))
}

fn draw_timers(f: &mut Frame<'_>, app: &App, area: Rect, hits: &mut Hits) {
    let [toolbar, list] = Layout::vertical([Constraint::Length(1), Constraint::Min(1)]).areas(area);
    widgets::draw_toolbar(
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
                "No timers — press n or click + New",
                Style::new().fg(muted()),
            ))),
            list,
        );
        return;
    }
    let mut lines = Vec::new();
    for (i, t) in app.timers.iter().enumerate() {
        let y = list.y + lines.len() as u16;
        if y + 1 >= list.bottom() {
            break;
        }
        hits.list_rows
            .push((i, Rect::new(list.x, y, list.width, 2)));
        let sel = i == app.list_sel;
        let base = if sel {
            row_style(true)
        } else if t.alert_pending {
            Style::new().fg(warn())
        } else {
            Style::new().fg(text_primary())
        };
        let state = match t.state {
            TimerState::Running => "▶",
            TimerState::Paused => "⏸",
            TimerState::Finished => "✓",
            TimerState::Idle => "·",
        };
        let rem = format_duration(t.remaining);
        let bar_w = list.width.saturating_sub(4) as usize;
        let bar = timer_bar(t.remaining, t.total, bar_w);
        lines.push(Line::from(Span::styled(
            format!("{state} {rem}  {}", t.label),
            base,
        )));
        lines.push(Line::from(Span::styled(
            bar,
            Style::new().fg(if sel { accent() } else { muted() }),
        )));
    }
    f.render_widget(Paragraph::new(lines), list);
}

fn draw_stopwatch(f: &mut Frame<'_>, app: &App, area: Rect, hits: &mut Hits) {
    let elapsed_text = format_duration(app.stopwatch.elapsed);
    let big_fits = area.width >= super::big::width(&elapsed_text) + 2 && area.height >= 14;
    let [toolbar, time_row, laps] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(if big_fits { super::big::HEIGHT + 3 } else { 4 }),
        Constraint::Min(1),
    ])
    .areas(area);
    widgets::draw_toolbar(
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
    let status = if app.stopwatch.running {
        "Running"
    } else if app.stopwatch.elapsed > std::time::Duration::ZERO {
        "Paused"
    } else {
        "Ready"
    };
    let face_style = Style::new().fg(accent()).add_modifier(Modifier::BOLD);
    let mut face = if big_fits {
        let mut lines = vec![Line::from("")];
        lines.extend(super::big::lines(&elapsed, face_style));
        lines
    } else {
        vec![Line::from(Span::styled(elapsed, face_style))]
    };
    face.push(Line::from(Span::styled(status, Style::new().fg(muted()))));
    f.render_widget(
        Paragraph::new(face).alignment(ratatui::layout::Alignment::Center),
        time_row,
    );
    if app.stopwatch.laps.is_empty() {
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                "Lap splits appear here (l or Lap)",
                Style::new().fg(muted()),
            ))),
            laps,
        );
        return;
    }
    let mut lines = vec![Line::from(Span::styled(
        " LAP   SPLIT",
        Style::new().fg(muted()).add_modifier(Modifier::DIM),
    ))];
    for (i, lap) in app.stopwatch.laps.iter().enumerate().rev() {
        let y = laps.y + lines.len() as u16;
        if y >= laps.bottom() {
            break;
        }
        hits.list_rows
            .push((i, Rect::new(laps.x, y, laps.width, 1)));
        let n = app.stopwatch.laps.len() - i;
        lines.push(Line::from(Span::styled(
            format!(" {n:>3}   {}", format_duration(*lap)),
            Style::new().fg(text_primary()),
        )));
    }
    f.render_widget(Paragraph::new(lines), laps);
}

use ratatui::Frame;
