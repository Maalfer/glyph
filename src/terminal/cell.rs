//! Screen cell model: one grid cell with its glyph, styles and flags.

use super::theme::{Color, DEFAULT_BG, DEFAULT_FG};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub c: char,
    /// Zero-width mark attached to `c` (combining diacritic, variation
    /// selector, ZWJ...). `None` for ordinary cells. Only one mark is
    /// kept; further marks on the same base are dropped.
    pub combining: Option<char>,
    /// Printed while inside an OSC 133 prompt zone (between the A and B
    /// marks). Lets line selection exclude the prompt exactly instead
    /// of guessing where the command starts.
    pub prompt: bool,
    pub fg: Color,
    pub bg: Color,
    pub bold: bool,
    pub dim: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    pub inverse: bool,
    pub width: u8,         // 1 = normal, 2 = wide lead, 0 = wide spacer
    pub hyperlink_id: u16, // 0 = none, 1..=N index + 1 into Terminal::hyperlinks
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            c: ' ',
            combining: None,
            prompt: false,
            fg: DEFAULT_FG,
            bg: DEFAULT_BG,
            bold: false,
            dim: false,
            italic: false,
            underline: false,
            strikethrough: false,
            inverse: false,
            width: 1,
            hyperlink_id: 0,
        }
    }
}

impl Cell {
    /// Append this cell's base character plus its combining mark, if any.
    /// Used for rendering (so the backing font can position the mark) and
    /// for copying text (so decomposed sequences survive a round trip).
    pub fn push_text(&self, out: &mut String) {
        out.push(self.c);
        if let Some(mark) = self.combining {
            out.push(mark);
        }
    }

    pub fn effective_fg(&self) -> Color {
        let mut fg = if self.inverse { self.bg } else { self.fg };
        if self.dim {
            fg = Color::rgb(fg.r / 2, fg.g / 2, fg.b / 2);
        }
        if self.bold {
            fg = Color::rgb(
                fg.r.saturating_add(20),
                fg.g.saturating_add(20),
                fg.b.saturating_add(20),
            );
        }
        fg
    }
    pub fn effective_bg(&self) -> Color {
        if self.inverse {
            self.fg
        } else {
            self.bg
        }
    }
}

#[derive(Clone, Debug)]
pub struct Cursor {
    pub row: usize,
    pub col: usize,
    pub visible: bool,
}

impl Default for Cursor {
    fn default() -> Self {
        Self {
            row: 0,
            col: 0,
            visible: true,
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct SavedCursor {
    pub(super) row: usize,
    pub(super) col: usize,
    pub(super) fg: Color,
    pub(super) bg: Color,
    pub(super) bold: bool,
    pub(super) dim: bool,
    pub(super) italic: bool,
    pub(super) underline: bool,
    pub(super) strikethrough: bool,
    pub(super) inverse: bool,
    pub(super) dec_graphics: bool,
    pub(super) in_prompt: bool,
}
