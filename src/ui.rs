//! Rendering and hit-test geometry.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout as RLayout, Position, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph};

use crate::app::{App, Overlay};

pub mod theme;

mod big;
mod content;
mod overlays;
mod sidebar;
mod status;
mod widgets;

use theme::*;

const COMPACT_WIDTH: u16 = 52;

#[derive(Debug, Default, Clone)]
pub struct Hits {
    pub sidebar: Rect,
    pub sidebar_rows: Vec<(usize, Rect)>,
    pub header_tabs: Vec<(usize, Rect)>,
    pub content: Rect,
    pub list_rows: Vec<(usize, Rect)>,
    pub buttons: Vec<(String, Rect)>,
    pub status_help: Rect,
    pub status_quit: Rect,
    pub overlay: Rect,
    pub overlay_confirm_yes: Rect,
    pub overlay_confirm_no: Rect,
}

impl Hits {
    pub fn button_at(&self, x: u16, y: u16) -> String {
        self.buttons
            .iter()
            .find(|(_, r)| r.contains(Position::new(x, y)))
            .map(|(t, _)| t.clone())
            .unwrap_or_default()
    }
}

pub fn draw(f: &mut Frame, app: &mut App) -> Hits {
    let area = f.area();
    f.render_widget(
        Block::new().style(Style::new().bg(background()).fg(text_primary())),
        area,
    );
    let mut hits = Hits::default();
    if area.height < 4 || area.width < 20 {
        let msg = Line::from(Span::styled(
            "Terminal too small — need at least 20×4",
            Style::new().fg(warn()),
        ));
        f.render_widget(
            Paragraph::new(msg).alignment(ratatui::layout::Alignment::Center),
            area,
        );
        return hits;
    }

    let compact = area.width < COMPACT_WIDTH;
    let header_rows = if compact { 2 } else { 1 };
    let [header, body, foot] = RLayout::vertical([
        Constraint::Length(header_rows),
        Constraint::Min(1),
        Constraint::Length(1),
    ])
    .areas(area);

    if compact {
        let [brand, tabs] =
            RLayout::vertical([Constraint::Length(1), Constraint::Length(1)]).areas(header);
        draw_header_brand(f, brand);
        widgets::draw_section_tabs(f, app, tabs, &mut hits);
    } else {
        draw_header_brand(f, header);
    }

    if compact {
        content::draw(f, app, body, &mut hits);
    } else {
        let sidebar_w = (area.width / 4).clamp(18, 28);
        let [side, main] =
            RLayout::horizontal([Constraint::Length(sidebar_w), Constraint::Min(24)]).areas(body);
        sidebar::draw(f, app, side, &mut hits);
        draw_vline(f, side.right(), body.y, body.height);
        content::draw(f, app, main, &mut hits);
    }

    status::draw(f, app, foot, &mut hits);
    draw_overlays(f, app, area, &mut hits);
    hits
}

fn draw_header_brand(f: &mut Frame, area: Rect) {
    use ratatui::style::Modifier;
    f.render_widget(Block::new().style(Style::new().bg(surface())), area);
    let line = Line::from(vec![
        Span::styled(
            " clock ",
            Style::new().fg(accent()).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            truncate(
                " · time · alarms · timers · stopwatch",
                area.width.saturating_sub(8) as usize,
            ),
            Style::new().fg(muted()),
        ),
    ]);
    f.render_widget(Paragraph::new(line), area);
}

fn draw_vline(f: &mut Frame, x: u16, y: u16, height: u16) {
    let x = x.saturating_sub(1);
    for row in y..y.saturating_add(height) {
        f.render_widget(
            Span::styled("│", Style::new().fg(border())),
            Rect::new(x, row, 1, 1),
        );
    }
}

fn draw_overlays(f: &mut Frame, app: &mut App, area: Rect, hits: &mut Hits) {
    match &app.overlay {
        Overlay::None => {}
        _ => overlays::draw_scrim(f, area),
    }
    match &app.overlay {
        Overlay::None => {}
        Overlay::Help => overlays::draw_help(f, area, hits),
        Overlay::ConfirmDelete { .. } => overlays::draw_confirm(f, area, hits),
        Overlay::AlarmForm { .. } => overlays::draw_alarm_form(f, app, area, hits),
        Overlay::TimerForm => overlays::draw_timer_form(f, app, area, hits),
    }
}

pub(crate) fn truncate(s: &str, width: usize) -> String {
    let n = s.chars().count();
    if n <= width {
        return s.to_string();
    }
    if width == 0 {
        return String::new();
    }
    let mut out: String = s.chars().take(width.saturating_sub(1)).collect();
    out.push('…');
    out
}

pub(crate) fn centered(area: Rect, w: u16, h: u16) -> Rect {
    let w = w.min(area.width);
    let h = h.min(area.height);
    Rect::new(
        area.x + (area.width - w) / 2,
        area.y + (area.height - h) / 2,
        w,
        h,
    )
}

pub(crate) fn row_style(active: bool) -> Style {
    if active {
        Style::new()
            .bg(surface_raised())
            .fg(accent())
            .add_modifier(highlight_mod())
    } else {
        Style::new().fg(text_primary())
    }
}

pub(crate) fn clear_rect(f: &mut Frame, rect: Rect) {
    f.render_widget(Clear, rect);
}

pub(crate) fn section_block(title: &str) -> Block<'static> {
    Block::new()
        .title(Span::styled(format!(" {title} "), Style::new().fg(muted())))
        .borders(ratatui::widgets::Borders::ALL)
        .border_style(Style::new().fg(border()))
        .style(Style::new().bg(surface()))
}
