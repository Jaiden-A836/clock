//! Large digits made of block characters, for the clock and stopwatch faces.

use ratatui::text::Line;

/// Height of a glyph in rows.
pub const HEIGHT: u16 = 5;

const DIGITS: [[&str; 5]; 10] = [
    ["███", "█ █", "█ █", "█ █", "███"],
    [" █ ", "██ ", " █ ", " █ ", "███"],
    ["███", "  █", "███", "█  ", "███"],
    ["███", "  █", "███", "  █", "███"],
    ["█ █", "█ █", "███", "  █", "  █"],
    ["███", "█  ", "███", "  █", "███"],
    ["███", "█  ", "███", "█ █", "███"],
    ["███", "  █", "  █", "  █", "  █"],
    ["███", "█ █", "███", "█ █", "███"],
    ["███", "█ █", "███", "  █", "███"],
];
const COLON: [&str; 5] = [" ", "█", " ", "█", " "];
const DOT: [&str; 5] = [" ", " ", " ", " ", "█"];

fn glyph(c: char) -> Option<&'static [&'static str; 5]> {
    match c {
        '0'..='9' => Some(&DIGITS[c as usize - '0' as usize]),
        ':' => Some(&COLON),
        '.' => Some(&DOT),
        _ => None,
    }
}

/// Width in columns of `text` drawn with big digits.
pub fn width(text: &str) -> u16 {
    let glyphs = text.chars().filter_map(glyph).count() as u16;
    let cells: u16 = text
        .chars()
        .filter_map(glyph)
        .map(|g| g[0].chars().count() as u16)
        .sum();
    cells + glyphs.saturating_sub(1)
}

/// The rows of `text`; characters without a glyph are skipped.
pub fn rows(text: &str) -> Vec<String> {
    (0..HEIGHT as usize)
        .map(|row| {
            text.chars()
                .filter_map(glyph)
                .map(|g| g[row])
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect()
}

pub fn lines(text: &str, style: ratatui::style::Style) -> Vec<Line<'static>> {
    rows(text)
        .into_iter()
        .map(|row| Line::from(ratatui::text::Span::styled(row, style)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_five_rows_of_equal_width() {
        let rows = rows("12:30");
        assert_eq!(rows.len(), 5);
        let widths: Vec<usize> = rows.iter().map(|r| r.chars().count()).collect();
        assert!(widths.iter().all(|w| *w == widths[0]));
        assert_eq!(widths[0] as u16, width("12:30"));
    }

    #[test]
    fn skips_unknown_characters() {
        assert_eq!(rows("1x").len(), 5);
        assert_eq!(width("x"), 0);
    }
}
