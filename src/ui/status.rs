//! Status bar and clickable footer actions.

use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};

use crate::app::{App, StatusKind};

use super::theme::*;
use super::{Hits, emphasis_style};

pub fn draw(f: &mut Frame<'_>, app: &App, area: Rect, hits: &mut Hits) {
    f.render_widget(Block::new().style(Style::new().bg(surface())), area);
    let help = Rect::new(area.x, area.y, 8, 1);
    let quit = Rect::new(area.right().saturating_sub(6), area.y, 6, 1);
    hits.status_help = help;
    hits.status_quit = quit;

    let hint = match app.section {
        crate::app::Section::Clock => "1-4 sections · Tab next",
        crate::app::Section::Alarms => "n new · e edit · t toggle · d delete",
        crate::app::Section::Timers => "n new · Space start · r reset",
        crate::app::Section::Stopwatch => "Space start · l lap · r reset",
    };

    let status = app.status.as_ref().map(|s| {
        let fg = match s.kind {
            StatusKind::Info => muted(),
            StatusKind::Ok => ok(),
            StatusKind::Warn => warn(),
            StatusKind::Err => err(),
        };
        Span::styled(format!(" {} ", s.text), Style::new().fg(fg))
    });

    let mut spans = vec![
        Span::styled(" ? help ", emphasis_style()),
        Span::styled(hint, Style::new().fg(muted())),
    ];
    if let Some(s) = status {
        spans.push(s);
    }
    spans.push(Span::raw(" "));
    spans.push(Span::styled(" q quit ", emphasis_style()));

    f.render_widget(Paragraph::new(Line::from(spans)), area);
}

use ratatui::Frame;
