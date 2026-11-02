//! "Industrial Forge" palette with terminal capability fallbacks.

use std::sync::OnceLock;

use ratatui::style::{Color, Modifier, Style};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorMode {
    TrueColor,
    Ansi256,
    Basic,
    NoColor,
}

pub fn detect_color_mode() -> ColorMode {
    if std::env::var_os("NO_COLOR").is_some() {
        return ColorMode::NoColor;
    }
    let term = std::env::var("TERM").unwrap_or_default();
    if term == "dumb" || term.is_empty() {
        return ColorMode::NoColor;
    }
    let colorterm = std::env::var("COLORTERM")
        .unwrap_or_default()
        .to_lowercase();
    if colorterm.contains("truecolor") || colorterm.contains("24bit") {
        return ColorMode::TrueColor;
    }
    if term.contains("256color") {
        return ColorMode::Ansi256;
    }
    ColorMode::Basic
}

static MODE: OnceLock<ColorMode> = OnceLock::new();

pub fn mode() -> ColorMode {
    *MODE.get_or_init(detect_color_mode)
}

fn nearest_256(r: u8, g: u8, b: u8) -> u8 {
    const LEVELS: [i32; 6] = [0, 95, 135, 175, 215, 255];
    let level_index = |v: u8| -> usize {
        LEVELS
            .iter()
            .enumerate()
            .min_by_key(|&(_, &l)| (l - v as i32).abs())
            .map(|(i, _)| i)
            .unwrap_or(0)
    };
    let dist = |a: (i32, i32, i32), b: (i32, i32, i32)| {
        let (dr, dg, db) = (a.0 - b.0, a.1 - b.1, a.2 - b.2);
        dr * dr + dg * dg + db * db
    };
    let (ri, gi, bi) = (level_index(r), level_index(g), level_index(b));
    let cube_rgb = (LEVELS[ri], LEVELS[gi], LEVELS[bi]);
    let cube_index = 16 + 36 * ri + 6 * gi + bi;
    let cube_dist = dist(cube_rgb, (r as i32, g as i32, b as i32));
    let gray = (r as i32 + g as i32 + b as i32) / 3;
    let gray_step = (((gray - 8).max(0)) / 10).min(23);
    let gray_val = 8 + 10 * gray_step;
    let gray_index = 232 + gray_step;
    let gray_dist = dist(
        (gray_val, gray_val, gray_val),
        (r as i32, g as i32, b as i32),
    );
    if gray_dist < cube_dist {
        gray_index as u8
    } else {
        cube_index as u8
    }
}

fn downgrade(c: Color, mode: ColorMode) -> Color {
    match mode {
        ColorMode::TrueColor => c,
        ColorMode::Ansi256 => match c {
            Color::Rgb(r, g, b) => Color::Indexed(nearest_256(r, g, b)),
            other => other,
        },
        ColorMode::Basic | ColorMode::NoColor => c,
    }
}

pub fn adapt(p: Palette, mode: ColorMode) -> Palette {
    match mode {
        ColorMode::TrueColor => p,
        ColorMode::Ansi256 => Palette {
            background: downgrade(p.background, mode),
            surface: downgrade(p.surface, mode),
            surface_raised: downgrade(p.surface_raised, mode),
            border: downgrade(p.border, mode),
            text_primary: downgrade(p.text_primary, mode),
            muted: downgrade(p.muted, mode),
            accent: downgrade(p.accent, mode),
            accent2: downgrade(p.accent2, mode),
            ok: downgrade(p.ok, mode),
            warn: downgrade(p.warn, mode),
            err: downgrade(p.err, mode),
            link: downgrade(p.link, mode),
            exec: downgrade(p.exec, mode),
        },
        ColorMode::Basic => Palette {
            background: Color::Black,
            surface: Color::Black,
            surface_raised: Color::DarkGray,
            border: Color::DarkGray,
            text_primary: Color::White,
            muted: Color::Gray,
            accent: Color::Yellow,
            accent2: Color::Red,
            ok: Color::Green,
            warn: Color::Yellow,
            err: Color::Red,
            link: Color::Cyan,
            exec: Color::Green,
        },
        ColorMode::NoColor => Palette {
            background: Color::Reset,
            surface: Color::Reset,
            surface_raised: Color::Reset,
            border: Color::Reset,
            text_primary: Color::Reset,
            muted: Color::Reset,
            accent: Color::Reset,
            accent2: Color::Reset,
            ok: Color::Reset,
            warn: Color::Reset,
            err: Color::Reset,
            link: Color::Reset,
            exec: Color::Reset,
        },
    }
}

pub fn highlight_mod() -> Modifier {
    if mode() == ColorMode::NoColor {
        Modifier::REVERSED
    } else {
        Modifier::empty()
    }
}

pub fn emphasis_style() -> Style {
    if mode() == ColorMode::NoColor {
        Style::new().add_modifier(Modifier::REVERSED)
    } else {
        Style::new().fg(background()).bg(accent())
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub background: Color,
    pub surface: Color,
    pub surface_raised: Color,
    pub border: Color,
    pub text_primary: Color,
    pub muted: Color,
    pub accent: Color,
    pub accent2: Color,
    pub ok: Color,
    pub warn: Color,
    pub err: Color,
    pub link: Color,
    pub exec: Color,
}

impl Default for Palette {
    fn default() -> Self {
        Palette {
            background: Color::Rgb(0x17, 0x1B, 0x21),
            surface: Color::Rgb(0x22, 0x27, 0x2F),
            surface_raised: Color::Rgb(0x34, 0x3B, 0x46),
            border: Color::Rgb(0x48, 0x51, 0x5D),
            text_primary: Color::Rgb(0xE5, 0xE8, 0xEE),
            muted: Color::Rgb(0x8F, 0x9C, 0xAC),
            accent: Color::Rgb(0xD9, 0x78, 0x39),
            accent2: Color::Rgb(0xA9, 0x4E, 0x3B),
            ok: Color::Rgb(0x79, 0xB8, 0x9B),
            warn: Color::Rgb(0xD5, 0xA1, 0x5F),
            err: Color::Rgb(0xD1, 0x7B, 0x70),
            link: Color::Rgb(0x8F, 0x9C, 0xAC),
            exec: Color::Rgb(0x79, 0xB8, 0x9B),
        }
    }
}

static PALETTE: OnceLock<Palette> = OnceLock::new();

pub fn init(p: Palette) {
    let m = mode();
    let _ = PALETTE.set(adapt(p, m));
}

fn get() -> &'static Palette {
    PALETTE.get_or_init(Palette::default)
}

pub fn background() -> Color {
    get().background
}
pub fn surface() -> Color {
    get().surface
}
pub fn surface_raised() -> Color {
    get().surface_raised
}
pub fn border() -> Color {
    get().border
}
pub fn text_primary() -> Color {
    get().text_primary
}
pub fn muted() -> Color {
    get().muted
}
pub fn accent() -> Color {
    get().accent
}
pub fn accent2() -> Color {
    get().accent2
}
pub fn warn() -> Color {
    get().warn
}
pub fn err() -> Color {
    get().err
}
pub fn ok() -> Color {
    get().ok
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_color_clears_every_role() {
        let p = adapt(Palette::default(), ColorMode::NoColor);
        for c in [p.background, p.accent, p.err, p.text_primary] {
            assert_eq!(c, Color::Reset);
        }
    }

    #[test]
    fn truecolor_accent_is_burnt_orange() {
        let p = adapt(Palette::default(), ColorMode::TrueColor);
        assert_eq!(p.accent, Color::Rgb(0xD9, 0x78, 0x39));
    }
}
