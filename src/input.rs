//! Single-line text field for prompts.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Debug, Clone, Default)]
pub struct Field {
    chars: Vec<char>,
    cursor: usize,
    anchor: Option<usize>,
}

impl Field {
    pub fn new(text: &str) -> Field {
        let chars: Vec<char> = text.chars().collect();
        let cursor = chars.len();
        Field {
            chars,
            cursor,
            anchor: None,
        }
    }

    pub fn text(&self) -> String {
        self.chars.iter().collect()
    }

    pub fn on_key(&mut self, k: KeyEvent) -> bool {
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        let alt = k.modifiers.contains(KeyModifiers::ALT);
        match k.code {
            KeyCode::Char(c) if !ctrl && !alt => {
                self.delete_selection();
                self.chars.insert(self.cursor, c);
                self.cursor += 1;
                true
            }
            KeyCode::Char('a') if ctrl => self.move_to(0),
            KeyCode::Char('e') if ctrl => self.move_to(self.chars.len()),
            KeyCode::Char('u') if ctrl => {
                self.chars.drain(0..self.cursor);
                self.cursor = 0;
                self.anchor = None;
                true
            }
            KeyCode::Char('k') if ctrl => {
                if self.cursor < self.chars.len() {
                    self.chars.remove(self.cursor);
                }
                self.anchor = None;
                true
            }
            KeyCode::Backspace => {
                if self.delete_selection() {
                    return true;
                }
                if self.cursor > 0 {
                    self.cursor -= 1;
                    self.chars.remove(self.cursor);
                    true
                } else {
                    false
                }
            }
            KeyCode::Delete => {
                if self.delete_selection() {
                    return true;
                }
                if self.cursor < self.chars.len() {
                    self.chars.remove(self.cursor);
                    true
                } else {
                    false
                }
            }
            KeyCode::Left => {
                if self.cursor > 0 {
                    self.cursor -= 1;
                    self.anchor = None;
                    true
                } else {
                    false
                }
            }
            KeyCode::Right => {
                if self.cursor < self.chars.len() {
                    self.cursor += 1;
                    self.anchor = None;
                    true
                } else {
                    false
                }
            }
            KeyCode::Home => self.move_to(0),
            KeyCode::End => self.move_to(self.chars.len()),
            _ => false,
        }
    }

    fn move_to(&mut self, pos: usize) -> bool {
        let pos = pos.min(self.chars.len());
        if self.cursor == pos {
            return false;
        }
        self.cursor = pos;
        self.anchor = None;
        true
    }

    fn delete_selection(&mut self) -> bool {
        let Some((lo, hi)) = self.range() else {
            return false;
        };
        self.chars.drain(lo..hi);
        self.cursor = lo;
        self.anchor = None;
        true
    }

    fn range(&self) -> Option<(usize, usize)> {
        let a = self.anchor?;
        let lo = a.min(self.cursor);
        let hi = a.max(self.cursor);
        if lo == hi { None } else { Some((lo, hi)) }
    }
}
