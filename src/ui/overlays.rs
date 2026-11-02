//! Modal dialogs.

use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Clear, Paragraph, Wrap};

use crate::app::App;
use crate::model::{Recurrence, weekday_short};
use chrono::{Datelike, Local};

use super::theme::*;
use super::{Hits, centered, clear_rect, emphasis_style};

pub fn draw_help(f: &mut Frame<'_>, area: Rect, hits: &mut Hits) {
    let rect = centered(area, 58, 14);
    paint_dialog(f, rect, hits, "Help", |f, inner| {
        let text = "\
Navigation: Tab / Shift+Tab or click sidebar · 1-4 jump sections
Alarms: n new · Enter/e edit · t toggle · d delete · alarms persist to disk
Timers: n new · Space start/pause · r reset · multiple timers run together
Stopwatch: Space start/pause · l lap · r reset
Mouse: click toolbar buttons, lists, footer help/quit
Alerts: terminal bell + desktop notification when supported
Alarms only fire while Clock is running · Esc closes dialogs · q quit";
        f.render_widget(
            Paragraph::new(text)
                .style(Style::new().fg(text_primary()))
                .wrap(Wrap { trim: true }),
            inner,
        );
    });
}

pub fn draw_scrim(f: &mut Frame<'_>, area: Rect) {
    f.render_widget(Block::new().style(Style::new().bg(surface_raised())), area);
}

pub fn draw_confirm(f: &mut Frame<'_>, area: Rect, hits: &mut Hits) {
    let rect = centered(area, 44, 7);
    paint_dialog(f, rect, hits, "Confirm delete", |f, inner| {
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled("Delete ", Style::new().fg(accent2())),
                Span::styled("selected item?", Style::new().fg(text_primary())),
            ])),
            inner,
        );
    });
    let yes = Rect::new(rect.x + 4, rect.bottom().saturating_sub(2), 10, 1);
    let no = Rect::new(rect.x + 18, rect.bottom().saturating_sub(2), 10, 1);
    hits.overlay_confirm_yes = yes;
    hits.overlay_confirm_no = no;
    draw_btn(f, yes, " Yes ");
    draw_btn(f, no, " No ");
}

pub fn draw_alarm_form(f: &mut Frame<'_>, app: &App, area: Rect, hits: &mut Hits) {
    let rect = centered(area, 50, 10);
    paint_dialog(f, rect, hits, "Alarm", |f, inner| {
        let lines = vec![
            Line::from(vec![
                Span::styled("Label: ", Style::new().fg(muted())),
                Span::styled(app.form_label.text(), Style::new().fg(text_primary())),
            ]),
            Line::from(vec![
                Span::styled("Time (HH:MM): ", Style::new().fg(muted())),
                Span::styled(app.form_time.text(), Style::new().fg(text_primary())),
            ]),
            Line::from(vec![
                Span::styled("Repeat: ", Style::new().fg(muted())),
                Span::styled(form_repeat_label(app), Style::new().fg(accent())),
            ]),
            Line::from(Span::styled(
                "Tab field · Shift+Tab cycle repeat · Enter save · Esc cancel",
                Style::new().fg(muted()),
            )),
        ];
        f.render_widget(Paragraph::new(lines), inner);
    });
}

pub fn draw_timer_form(f: &mut Frame<'_>, app: &App, area: Rect, hits: &mut Hits) {
    let rect = centered(area, 50, 9);
    paint_dialog(f, rect, hits, "Timer", |f, inner| {
        let lines = vec![
            Line::from(vec![
                Span::styled("Label: ", Style::new().fg(muted())),
                Span::styled(app.form_label.text(), Style::new().fg(text_primary())),
            ]),
            Line::from(vec![
                Span::styled("Duration: ", Style::new().fg(muted())),
                Span::styled(app.form_time.text(), Style::new().fg(text_primary())),
            ]),
            Line::from(Span::styled(
                "Duration as seconds, M:SS, or H:MM:SS · Tab fields · Enter save",
                Style::new().fg(muted()),
            )),
        ];
        f.render_widget(Paragraph::new(lines), inner);
    });
}

fn form_repeat_label(app: &App) -> String {
    if app.form_recurrence == Recurrence::Weekly {
        let wd = app.form_weekly_on.unwrap_or_else(|| Local::now().weekday());
        format!("Weekly ({})", weekday_short(wd))
    } else {
        app.form_recurrence.label().to_string()
    }
}

fn paint_dialog<F>(f: &mut Frame<'_>, rect: Rect, hits: &mut Hits, title: &str, body: F)
where
    F: FnOnce(&mut Frame<'_>, Rect),
{
    clear_rect(f, rect);
    hits.overlay = rect;
    let block = Block::new()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(accent()))
        .style(Style::new().bg(surface()))
        .title(Span::styled(title, Style::new().fg(muted())));
    f.render_widget(Clear, rect);
    f.render_widget(block, rect);
    let inner = Rect::new(
        rect.x + 2,
        rect.y + 1,
        rect.width.saturating_sub(4),
        rect.height.saturating_sub(2),
    );
    body(f, inner);
}

fn draw_btn(f: &mut Frame<'_>, area: Rect, label: &str) {
    clear_rect(f, area);
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(label, emphasis_style()))),
        area,
    );
}

use ratatui::Frame;
