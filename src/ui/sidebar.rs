//! Section navigation sidebar.

use ratatui::style::Modifier;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};

use crate::app::{App, Section};

use super::theme::*;
use super::{Hits, row_style, truncate};

pub fn draw(f: &mut Frame<'_>, app: &App, area: Rect, hits: &mut Hits) {
    f.render_widget(Block::new().style(Style::new().bg(surface())), area);
    hits.sidebar = area;
    hits.sidebar_rows.clear();
    if area.height < 2 {
        return;
    }
    let header = Line::from(Span::styled(
        " Sections ",
        Style::new().fg(muted()).add_modifier(Modifier::DIM),
    ));
    f.render_widget(
        Paragraph::new(header),
        Rect::new(area.x, area.y, area.width, 1),
    );
    let list_area = Rect::new(
        area.x,
        area.y.saturating_add(1),
        area.width,
        area.height.saturating_sub(1),
    );
    let inner_w = list_area.width.saturating_sub(2) as usize;
    let mut lines: Vec<Line> = Vec::new();
    for (i, section) in Section::ALL.iter().enumerate() {
        let y = list_area.y + lines.len() as u16;
        let row = Rect::new(list_area.x, y, list_area.width, 1);
        hits.sidebar_rows.push((i, row));
        let active = app.section == *section;
        let on_cursor = app.sidebar_sel == i;
        let style = if on_cursor {
            row_style(true)
        } else if active {
            Style::new().fg(accent()).add_modifier(Modifier::BOLD)
        } else {
            Style::new().fg(text_primary())
        };
        let marker = if active { "▎" } else { " " };
        let label = truncate(section.label(), inner_w.saturating_sub(4));
        lines.push(Line::from(vec![
            Span::styled(marker, Style::new().fg(accent())),
            Span::styled(format!(" {} ", section.icon()), style),
            Span::styled(label, style),
        ]));
    }
    let para = Paragraph::new(lines);
    f.render_widget(para, list_area);
}

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
