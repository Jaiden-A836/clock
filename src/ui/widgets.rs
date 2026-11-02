//! Shared chrome: toolbar buttons and section tabs.

use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use super::theme::*;
use super::{Hits, clear_rect, emphasis_style, truncate};

pub fn draw_button(f: &mut Frame<'_>, rect: Rect, label: &str, tag: &str, hits: &mut Hits) {
    hits.buttons.push((tag.to_string(), rect));
    clear_rect(f, rect);
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            format!(" {label} "),
            emphasis_style(),
        ))),
        rect,
    );
}

pub fn draw_toolbar(f: &mut Frame<'_>, area: Rect, hits: &mut Hits, labels: &[(&str, &str)]) {
    let mut x = area.x;
    for (tag, label) in labels {
        let w = (label.chars().count() as u16 + 2).min(area.width.saturating_sub(x - area.x));
        if w == 0 {
            break;
        }
        let rect = Rect::new(x, area.y, w, 1);
        draw_button(f, rect, label, tag, hits);
        x = x.saturating_add(w).saturating_add(1);
    }
}

pub fn draw_section_tabs(f: &mut Frame<'_>, app: &crate::app::App, area: Rect, hits: &mut Hits) {
    use crate::app::Section;
    hits.header_tabs.clear();
    let mut x = area.x;
    for (i, section) in Section::ALL.iter().enumerate() {
        let label = format!(" {} ", section.label());
        let w = (label.chars().count() as u16).min(area.width.saturating_sub(x - area.x));
        if w == 0 {
            break;
        }
        let rect = Rect::new(x, area.y, w, 1);
        hits.header_tabs.push((i, rect));
        let active = app.section == *section;
        let style = if active {
            emphasis_style()
        } else {
            Style::new().fg(muted())
        };
        clear_rect(f, rect);
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(
                truncate(&label, w as usize),
                style,
            ))),
            rect,
        );
        x = x.saturating_add(w).saturating_add(1);
    }
}

use ratatui::Frame;
