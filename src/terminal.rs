use std::collections::VecDeque;
use vte::{Params, Parser, Perform};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

pub const DEFAULT_FG: Color = Color::rgb(0xd8, 0xde, 0xe9);
pub const DEFAULT_BG: Color = Color::rgb(0x14, 0x16, 0x1b);

#[derive(Clone, Debug)]
pub struct Theme {
    pub name: String,
    pub fg: Color,
    pub bg: Color,
    pub panel: Color,
    pub accent: Color,
    pub cursor: Color,
    pub selection: Color,
}

impl Theme {
    pub fn nord() -> Self {
        Self {
            name: "Nord".into(),
            fg: Color::rgb(0xd8, 0xde, 0xe9),
            bg: Color::rgb(0x14, 0x16, 0x1b),
            panel: Color::rgb(0x1a, 0x1d, 0x24),
            accent: Color::rgb(0x88, 0xc0, 0xd0),
            cursor: Color::rgb(0x88, 0xc0, 0xd0),
            selection: Color::rgb(0x3b, 0x42, 0x52),
        }
    }

    pub fn dark() -> Self {
        Self {
            name: "Oscuro".into(),
            fg: Color::rgb(0xe6, 0xe8, 0xeb),
            bg: Color::rgb(0x0b, 0x0d, 0x12),
            panel: Color::rgb(0x12, 0x14, 0x1c),
            accent: Color::rgb(0x7c, 0x6d, 0xff),
            cursor: Color::rgb(0x7c, 0x6d, 0xff),
            selection: Color::rgb(0x2d, 0x2f, 0x3a),
        }
    }
    pub fn dracula() -> Self {
        Self {
            name: "Dracula".into(),
            fg: Color::rgb(0xf8, 0xf8, 0xf2),
            bg: Color::rgb(0x1e, 0x1f, 0x29),
            panel: Color::rgb(0x28, 0x2a, 0x36),
            accent: Color::rgb(0xbd, 0x93, 0xf9),
            cursor: Color::rgb(0xff, 0x79, 0xc6),
            selection: Color::rgb(0x44, 0x47, 0x5a),
        }
    }
    pub fn monokai() -> Self {
        Self {
            name: "Monokai".into(),
            fg: Color::rgb(0xf8, 0xf8, 0xf2),
            bg: Color::rgb(0x1e, 0x1e, 0x1a),
            panel: Color::rgb(0x2a, 0x2a, 0x24),
            accent: Color::rgb(0xa6, 0xe2, 0x2e),
            cursor: Color::rgb(0xf9, 0x26, 0x72),
            selection: Color::rgb(0x49, 0x48, 0x3e),
        }
    }
    pub fn solarized_dark() -> Self {
        Self {
            name: "Solarized Dark".into(),
            fg: Color::rgb(0x93, 0xa1, 0xa1),
            bg: Color::rgb(0x00, 0x2b, 0x36),
            panel: Color::rgb(0x07, 0x36, 0x42),
            accent: Color::rgb(0x2a, 0xa1, 0x98),
            cursor: Color::rgb(0x2a, 0xa1, 0x98),
            selection: Color::rgb(0x07, 0x36, 0x42),
        }
    }
    pub fn light() -> Self {
        Self {
            name: "Claro".into(),
            fg: Color::rgb(0x2e, 0x34, 0x40),
            bg: Color::rgb(0xf5, 0xf7, 0xfa),
            panel: Color::rgb(0xe8, 0xec, 0xf1),
            accent: Color::rgb(0x5e, 0x81, 0xac),
            cursor: Color::rgb(0x5e, 0x81, 0xac),
            selection: Color::rgb(0xd8, 0xde, 0xe9),
        }
    }
    pub fn presets() -> Vec<Self> {
        vec![
            Self::dark(),
            Self::nord(),
            Self::dracula(),
            Self::monokai(),
            Self::solarized_dark(),
            Self::light(),
        ]
    }
}

fn ansi_color(idx: u8) -> Color {
    match idx {
        0 => Color::rgb(0x3b, 0x42, 0x52),  // black
        1 => Color::rgb(0xbf, 0x61, 0x6a),  // red
        2 => Color::rgb(0xa3, 0xbe, 0x8c),  // green
        3 => Color::rgb(0xeb, 0xcb, 0x8b),  // yellow
        4 => Color::rgb(0x81, 0xa1, 0xc1),  // blue
        5 => Color::rgb(0xb4, 0x8e, 0xad),  // magenta
        6 => Color::rgb(0x88, 0xc0, 0xd0),  // cyan
        7 => Color::rgb(0xe5, 0xe9, 0xf0),  // white
        8 => Color::rgb(0x4c, 0x56, 0x6a),  // bright black
        9 => Color::rgb(0xbf, 0x61, 0x6a),  // bright red
        10 => Color::rgb(0xa3, 0xbe, 0x8c), // bright green
        11 => Color::rgb(0xeb, 0xcb, 0x8b), // bright yellow
        12 => Color::rgb(0x81, 0xa1, 0xc1), // bright blue
        13 => Color::rgb(0xb4, 0x8e, 0xad), // bright magenta
        14 => Color::rgb(0x8f, 0xbc, 0xbb), // bright cyan
        15 => Color::rgb(0xec, 0xef, 0xf4), // bright white
        // 256 color
        16..=231 => {
            let i = idx - 16;
            let r = (i / 36) % 6;
            let g = (i / 6) % 6;
            let b = i % 6;
            let to = |v: u8| if v == 0 { 0 } else { 55 + 40 * v };
            Color::rgb(to(r), to(g), to(b))
        }
        232..=255 => {
            let v = 8 + 10 * (idx - 232);
            Color::rgb(v, v, v)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub c: char,
    pub fg: Color,
    pub bg: Color,
    pub bold: bool,
    pub dim: bool,
    pub italic: bool,
    pub underline: bool,
    pub inverse: bool,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            c: ' ',
            fg: DEFAULT_FG,
            bg: DEFAULT_BG,
            bold: false,
            dim: false,
            italic: false,
            underline: false,
            inverse: false,
        }
    }
}

impl Cell {
    pub fn effective_fg(&self) -> Color {
        let mut fg = if self.inverse { self.bg } else { self.fg };
        if self.dim {
            fg = Color::rgb(fg.r / 2, fg.g / 2, fg.b / 2);
        }
        if self.bold {
            // slight brighten for bold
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
struct SavedCursor {
    row: usize,
    col: usize,
    fg: Color,
    bg: Color,
    bold: bool,
    dim: bool,
    italic: bool,
    underline: bool,
    inverse: bool,
}

pub struct Terminal {
    pub cols: usize,
    pub rows: usize,
    pub screen: Vec<Vec<Cell>>,
    pub scrollback: VecDeque<Vec<Cell>>,
    pub max_scrollback: usize,
    pub cursor: Cursor,
    pub title: String,
    parser: Parser,
    // defaults (theme)
    pub default_fg: Color,
    pub default_bg: Color,
    // current style
    fg: Color,
    bg: Color,
    bold: bool,
    dim: bool,
    italic: bool,
    underline: bool,
    inverse: bool,
    // scroll region
    scroll_top: usize,
    scroll_bottom: usize, // inclusive
    saved: Option<SavedCursor>,
    // alternate screen
    pub alt_screen: Option<Vec<Vec<Cell>>>,
    alt_cursor: Option<Cursor>,
    alt_scrollback: Option<VecDeque<Vec<Cell>>>,
    pub application_cursor: bool,
    pub bracketed_paste: bool,
    // wrap state
    wrap_pending: bool,
    // scrollback view offset (0 = bottom/live)
    pub scroll_offset: usize,
    // dirty flag
    pub dirty: bool,
    // response buffer to send back to PTY
    pub responses: Vec<Vec<u8>>,
}

impl Terminal {
    pub fn new(cols: usize, rows: usize) -> Self {
        let cols = cols.max(2);
        let rows = rows.max(2);
        Self {
            cols,
            rows,
            screen: vec![vec![Cell::default(); cols]; rows],
            scrollback: VecDeque::new(),
            max_scrollback: 5000,
            cursor: Cursor::default(),
            title: "Glyph Terminal".to_string(),
            parser: Parser::new(),
            default_fg: DEFAULT_FG,
            default_bg: DEFAULT_BG,
            fg: DEFAULT_FG,
            bg: DEFAULT_BG,
            bold: false,
            dim: false,
            italic: false,
            underline: false,
            inverse: false,
            scroll_top: 0,
            scroll_bottom: rows - 1,
            saved: None,
            alt_screen: None,
            alt_cursor: None,
            alt_scrollback: None,
            application_cursor: false,
            bracketed_paste: false,
            wrap_pending: false,
            scroll_offset: 0,
            dirty: true,
            responses: Vec::new(),
        }
    }

    pub fn apply_theme(&mut self, theme: &Theme) {
        let old_bg = self.default_bg;
        let old_fg = self.default_fg;
        self.default_fg = theme.fg;
        self.default_bg = theme.bg;
        self.fg = theme.fg;
        self.bg = theme.bg;
        // Best-effort: update cells that were using the old defaults so the theme applies visibly.
        for row in self.screen.iter_mut() {
            for cell in row.iter_mut() {
                if cell.bg == old_bg {
                    cell.bg = theme.bg;
                }
                if cell.fg == old_fg {
                    cell.fg = theme.fg;
                }
            }
        }
        for row in self.scrollback.iter_mut() {
            for cell in row.iter_mut() {
                if cell.bg == old_bg {
                    cell.bg = theme.bg;
                }
                if cell.fg == old_fg {
                    cell.fg = theme.fg;
                }
            }
        }
        self.dirty = true;
    }

    pub fn resize(&mut self, cols: usize, rows: usize) {
        let cols = cols.max(2);
        let rows = rows.max(2);
        if cols == self.cols && rows == self.rows {
            return;
        }
        let mut new_screen = vec![vec![Cell::default(); cols]; rows];
        for r in 0..rows.min(self.rows) {
            for c in 0..cols.min(self.cols) {
                new_screen[r][c] = self.screen[r][c];
            }
        }
        self.screen = new_screen;
        if let Some(ref mut alt) = self.alt_screen {
            let mut new_alt = vec![vec![Cell::default(); cols]; rows];
            for r in 0..rows.min(alt.len()) {
                for c in 0..cols.min(alt[0].len()) {
                    new_alt[r][c] = alt[r][c];
                }
            }
            *alt = new_alt;
        }
        self.cols = cols;
        self.rows = rows;
        self.scroll_top = 0;
        self.scroll_bottom = rows - 1;
        self.cursor.row = self.cursor.row.min(rows - 1);
        self.cursor.col = self.cursor.col.min(cols - 1);
        self.dirty = true;
    }

    pub fn advance_bytes(&mut self, bytes: &[u8]) {
        let mut parser = std::mem::take(&mut self.parser);
        let mut performer = Performer { t: self };
        for b in bytes.iter().copied() {
            parser.advance(&mut performer, b);
        }
        performer.t.parser = parser;
        self.dirty = true;
    }

    fn blank_line(&self) -> Vec<Cell> {
        let mut cell = Cell::default();
        cell.fg = self.default_fg;
        cell.bg = self.default_bg;
        vec![cell; self.cols]
    }

    fn erase_line(&self) -> Vec<Cell> {
        let mut cell = Cell::default();
        cell.fg = self.default_fg;
        cell.bg = self.bg; // use current bg for erase (bce behavior)
        vec![cell; self.cols]
    }

    fn current_cell(&self, c: char) -> Cell {
        Cell {
            c,
            fg: self.fg,
            bg: self.bg,
            bold: self.bold,
            dim: self.dim,
            italic: self.italic,
            underline: self.underline,
            inverse: self.inverse,
        }
    }

    fn newline(&mut self) {
        if self.cursor.row == self.scroll_bottom {
            self.scroll_up(1);
        } else if self.cursor.row + 1 < self.rows {
            self.cursor.row += 1;
        }
    }

    fn scroll_up(&mut self, n: usize) {
        for _ in 0..n {
            if self.scroll_top == 0 && self.alt_screen.is_none() {
                let line = self.screen.remove(0);
                self.scrollback.push_back(line);
                if self.scrollback.len() > self.max_scrollback {
                    self.scrollback.pop_front();
                }
                self.screen.push(self.erase_line());
            } else {
                // scroll within region
                if self.scroll_top <= self.scroll_bottom && self.scroll_bottom < self.rows {
                    self.screen.remove(self.scroll_top);
                    self.screen.insert(self.scroll_bottom, self.erase_line());
                }
            }
        }
    }

    fn scroll_down(&mut self, n: usize) {
        for _ in 0..n {
            if self.scroll_top <= self.scroll_bottom && self.scroll_bottom < self.rows {
                self.screen.remove(self.scroll_bottom);
                self.screen.insert(self.scroll_top, self.erase_line());
            }
        }
    }

    fn put_char(&mut self, c: char) {
        if self.wrap_pending {
            self.cursor.col = 0;
            self.newline();
            self.wrap_pending = false;
        }
        let row = self.cursor.row.min(self.rows - 1);
        let col = self.cursor.col.min(self.cols - 1);
        self.screen[row][col] = self.current_cell(c);
        if self.cursor.col + 1 >= self.cols {
            self.wrap_pending = true;
        } else {
            self.cursor.col += 1;
        }
    }

    pub fn scroll_view_up(&mut self, lines: usize) {
        let max = self.scrollback.len();
        self.scroll_offset = (self.scroll_offset + lines).min(max);
        self.dirty = true;
    }

    pub fn scroll_view_down(&mut self, lines: usize) {
        self.scroll_offset = self.scroll_offset.saturating_sub(lines);
        self.dirty = true;
    }

    pub fn scroll_view_to_bottom(&mut self) {
        self.scroll_offset = 0;
        self.dirty = true;
    }

    pub fn clear(&mut self) {
        self.screen = vec![vec![Cell::default(); self.cols]; self.rows];
        self.scrollback.clear();
        self.cursor.row = 0;
        self.cursor.col = 0;
        self.wrap_pending = false;
        self.scroll_offset = 0;
        self.dirty = true;
        // Keep current style defaults/theme colors by repainting defaults
        for row in self.screen.iter_mut() {
            for cell in row.iter_mut() {
                cell.fg = self.default_fg;
                cell.bg = self.default_bg;
            }
        }
    }

    pub fn visible_lines(&self) -> Vec<(Vec<Cell>, bool)> {
        // returns (line, is_current_cursor_line)
        let mut out = Vec::with_capacity(self.rows);
        let total_scrollback = self.scrollback.len();
        for i in 0..self.rows {
            let line = if self.scroll_offset > 0 {
                // compute index from scrollback+screen
                let global = (total_scrollback + i) as isize - self.scroll_offset as isize;
                if global < 0 {
                    Some(self.blank_line())
                } else if (global as usize) < total_scrollback {
                    Some(self.scrollback[global as usize].clone())
                } else {
                    let si = (global as usize) - total_scrollback;
                    if si < self.rows {
                        Some(self.screen[si].clone())
                    } else {
                        Some(self.blank_line())
                    }
                }
            } else {
                Some(self.screen[i].clone())
            };
            let is_cursor = self.scroll_offset == 0 && i == self.cursor.row;
            out.push((line.unwrap_or_else(|| self.blank_line()), is_cursor));
        }
        out
    }

    fn save_cursor(&mut self) {
        self.saved = Some(SavedCursor {
            row: self.cursor.row,
            col: self.cursor.col,
            fg: self.fg,
            bg: self.bg,
            bold: self.bold,
            dim: self.dim,
            italic: self.italic,
            underline: self.underline,
            inverse: self.inverse,
        });
    }

    fn restore_cursor(&mut self) {
        if let Some(s) = self.saved.clone() {
            self.cursor.row = s.row.min(self.rows.saturating_sub(1));
            self.cursor.col = s.col.min(self.cols.saturating_sub(1));
            self.fg = s.fg;
            self.bg = s.bg;
            self.bold = s.bold;
            self.dim = s.dim;
            self.italic = s.italic;
            self.underline = s.underline;
            self.inverse = s.inverse;
            self.wrap_pending = false;
        }
    }

    fn enter_alt_screen(&mut self) {
        if self.alt_screen.is_none() {
            self.alt_screen = Some(self.screen.clone());
            self.alt_cursor = Some(self.cursor.clone());
            self.alt_scrollback = Some(self.scrollback.clone());
            self.screen = vec![vec![Cell::default(); self.cols]; self.rows];
            self.scrollback.clear();
            self.cursor.row = 0;
            self.cursor.col = 0;
            self.scroll_offset = 0;
        }
    }

    fn leave_alt_screen(&mut self) {
        if let Some(screen) = self.alt_screen.take() {
            self.screen = screen;
            if let Some(c) = self.alt_cursor.take() {
                self.cursor = c;
            }
            if let Some(sb) = self.alt_scrollback.take() {
                self.scrollback = sb;
            }
            self.scroll_offset = 0;
        }
    }
}

struct Performer<'a> {
    t: &'a mut Terminal,
}

impl<'a> Performer<'a> {
    fn csi_param(params: &Params, idx: usize, default: usize) -> usize {
        params
            .iter()
            .nth(idx)
            .and_then(|p| p.first().copied())
            .map(|v| v as usize)
            .filter(|v| *v != 0)
            .unwrap_or(default)
    }
    fn csi_param0(params: &Params, idx: usize, default: usize) -> usize {
        params
            .iter()
            .nth(idx)
            .and_then(|p| p.first().copied())
            .map(|v| v as usize)
            .unwrap_or(default)
    }
}

impl<'a> Perform for Performer<'a> {
    fn print(&mut self, c: char) {
        self.t.put_char(c);
    }

    fn execute(&mut self, byte: u8) {
        match byte {
            b'\n' | 0x0b | 0x0c => {
                // LF / VT / FF
                self.t.wrap_pending = false;
                self.t.newline();
            }
            b'\r' => {
                self.t.cursor.col = 0;
                self.t.wrap_pending = false;
            }
            b'\x08' => {
                // BS
                self.t.wrap_pending = false;
                self.t.cursor.col = self.t.cursor.col.saturating_sub(1);
            }
            b'\t' => {
                let next = (self.t.cursor.col / 8 + 1) * 8;
                self.t.cursor.col = next.min(self.t.cols - 1);
            }
            0x07 => { /* BEL - ignore */ }
            _ => {}
        }
    }

    fn hook(&mut self, _params: &Params, _intermediates: &[u8], _ignore: bool, _action: char) {}
    fn put(&mut self, _byte: u8) {}
    fn unhook(&mut self) {}

    fn osc_dispatch(&mut self, params: &[&[u8]], _bell_terminated: bool) {
        if params.is_empty() {
            return;
        }
        // OSC 0;title or OSC 2;title
        if params[0] == b"0" || params[0] == b"2" {
            if let Some(title) = params.get(1) {
                if let Ok(s) = std::str::from_utf8(title) {
                    self.t.title = s.to_string();
                }
            }
        }
    }

    fn csi_dispatch(&mut self, params: &Params, intermediates: &[u8], _ignore: bool, action: char) {
        let p = |idx: usize, def: usize| Self::csi_param(params, idx, def);
        let p0 = |idx: usize, def: usize| Self::csi_param0(params, idx, def);
        let private = intermediates.contains(&b'?');
        match action {
            'A' => {
                // CUU
                let n = p(0, 1);
                self.t.cursor.row = self.t.cursor.row.saturating_sub(n);
                self.t.wrap_pending = false;
            }
            'B' => {
                // CUD
                let n = p(0, 1);
                self.t.cursor.row = (self.t.cursor.row + n).min(self.t.rows - 1);
                self.t.wrap_pending = false;
            }
            'C' => {
                // CUF
                let n = p(0, 1);
                self.t.cursor.col = (self.t.cursor.col + n).min(self.t.cols - 1);
                self.t.wrap_pending = false;
            }
            'D' => {
                // CUB
                let n = p(0, 1);
                self.t.cursor.col = self.t.cursor.col.saturating_sub(n);
                self.t.wrap_pending = false;
            }
            'E' => {
                // CNL
                let n = p(0, 1);
                self.t.cursor.row = (self.t.cursor.row + n).min(self.t.rows - 1);
                self.t.cursor.col = 0;
                self.t.wrap_pending = false;
            }
            'F' => {
                // CPL
                let n = p(0, 1);
                self.t.cursor.row = self.t.cursor.row.saturating_sub(n);
                self.t.cursor.col = 0;
                self.t.wrap_pending = false;
            }
            'G' => {
                // CHA
                let n = p(0, 1);
                self.t.cursor.col = n.saturating_sub(1).min(self.t.cols - 1);
                self.t.wrap_pending = false;
            }
            'H' | 'f' => {
                // CUP
                let row = p(0, 1).saturating_sub(1).min(self.t.rows - 1);
                let col = p(1, 1).saturating_sub(1).min(self.t.cols - 1);
                self.t.cursor.row = row;
                self.t.cursor.col = col;
                self.t.wrap_pending = false;
            }
            'J' => {
                // ED
                let mode = p0(0, 0);
                let row = self.t.cursor.row;
                let col = self.t.cursor.col;
                match mode {
                    0 => {
                        // clear from cursor to end
                        for c in col..self.t.cols {
                            let mut cell = self.t.current_cell(' ');
                            cell.c = ' ';
                            self.t.screen[row][c] = cell;
                        }
                        for r in (row + 1)..self.t.rows {
                            self.t.screen[r] = self.t.erase_line();
                        }
                    }
                    1 => {
                        for r in 0..row {
                            self.t.screen[r] = self.t.erase_line();
                        }
                        for c in 0..=col.min(self.t.cols - 1) {
                            let mut cell = self.t.current_cell(' ');
                            cell.c = ' ';
                            self.t.screen[row][c] = cell;
                        }
                    }
                    2 | 3 => {
                        for r in 0..self.t.rows {
                            self.t.screen[r] = self.t.erase_line();
                        }
                        if mode == 3 {
                            self.t.scrollback.clear();
                        }
                    }
                    _ => {}
                }
            }
            'K' => {
                // EL
                let mode = p0(0, 0);
                let row = self.t.cursor.row;
                let col = self.t.cursor.col;
                let blank = |t: &Terminal| {
                    let mut c = t.current_cell(' ');
                    c.c = ' ';
                    c
                };
                match mode {
                    0 => {
                        for c in col..self.t.cols {
                            self.t.screen[row][c] = blank(self.t);
                        }
                    }
                    1 => {
                        for c in 0..=col.min(self.t.cols - 1) {
                            self.t.screen[row][c] = blank(self.t);
                        }
                    }
                    2 => {
                        for c in 0..self.t.cols {
                            self.t.screen[row][c] = blank(self.t);
                        }
                    }
                    _ => {}
                }
            }
            'L' => {
                // IL
                let n = p(0, 1);
                let row = self.t.cursor.row;
                if row >= self.t.scroll_top && row <= self.t.scroll_bottom {
                    for _ in 0..n {
                        self.t.screen.remove(self.t.scroll_bottom);
                        self.t.screen.insert(row, self.t.erase_line());
                    }
                }
            }
            'M' => {
                // DL
                let n = p(0, 1);
                let row = self.t.cursor.row;
                if row >= self.t.scroll_top && row <= self.t.scroll_bottom {
                    for _ in 0..n {
                        self.t.screen.remove(row);
                        self.t
                            .screen
                            .insert(self.t.scroll_bottom, self.t.erase_line());
                    }
                }
            }
            'P' => {
                // DCH
                let n = p(0, 1);
                let row = self.t.cursor.row;
                let col = self.t.cursor.col;
                for _ in 0..n.min(self.t.cols.saturating_sub(col)) {
                    self.t.screen[row].remove(col);
                    let mut cell = self.t.current_cell(' ');
                    cell.c = ' ';
                    self.t.screen[row].push(cell);
                }
            }
            '@' => {
                // ICH
                let n = p(0, 1);
                let row = self.t.cursor.row;
                let col = self.t.cursor.col;
                for _ in 0..n.min(self.t.cols.saturating_sub(col)) {
                    self.t.screen[row].pop();
                    let mut cell = self.t.current_cell(' ');
                    cell.c = ' ';
                    self.t.screen[row].insert(col, cell);
                }
            }
            'S' => {
                // SU
                let n = p(0, 1);
                self.t.scroll_up(n);
            }
            'T' => {
                // SD
                let n = p(0, 1);
                self.t.scroll_down(n);
            }
            'd' => {
                // VPA
                let row = p(0, 1).saturating_sub(1).min(self.t.rows - 1);
                self.t.cursor.row = row;
                self.t.wrap_pending = false;
            }
            'r' => {
                // DECSTBM
                let top = p(0, 1).saturating_sub(1);
                let bottom = p(1, self.t.rows).saturating_sub(1).min(self.t.rows - 1);
                if top < bottom {
                    self.t.scroll_top = top;
                    self.t.scroll_bottom = bottom;
                }
                self.t.cursor.row = 0;
                self.t.cursor.col = 0;
                self.t.wrap_pending = false;
            }
            'm' => {
                // SGR
                self.handle_sgr(params);
            }
            's' => {
                self.t.save_cursor();
            }
            'u' => {
                self.t.restore_cursor();
            }
            'h' | 'l' => {
                // modes
                let set = action == 'h';
                // collect params
                let mut vals: Vec<u16> = Vec::new();
                for group in params.iter() {
                    for v in group.iter() {
                        vals.push(*v);
                    }
                }
                for v in vals {
                    match (private, v) {
                        (true, 25) => {
                            self.t.cursor.visible = set;
                        }
                        (true, 1049) | (true, 1047) | (true, 47) => {
                            if set {
                                self.t.enter_alt_screen();
                            } else {
                                self.t.leave_alt_screen();
                            }
                        }
                        (true, 1) => {
                            self.t.application_cursor = set;
                        }
                        (true, 2004) => {
                            self.t.bracketed_paste = set;
                        }
                        (true, 7) => { /* autowrap - ignore, we wrap */ }
                        (true, 12) => { /* cursor blink */ }
                        _ => {}
                    }
                }
            }
            'n' => {
                // DSR
                let v = p0(0, 0);
                if v == 6 {
                    // cursor position report
                    let resp = format!("\x1b[{};{}R", self.t.cursor.row + 1, self.t.cursor.col + 1);
                    self.t.responses.push(resp.into_bytes());
                } else if v == 5 {
                    self.t.responses.push(b"\x1b[0n".to_vec());
                }
            }
            'c' => {
                // DA
                if !private {
                    self.t.responses.push(b"\x1b[?6c".to_vec());
                }
            }
            _ => {}
        }
    }

    fn esc_dispatch(&mut self, intermediates: &[u8], _ignore: bool, byte: u8) {
        match (intermediates, byte) {
            (b"", b'7') => self.t.save_cursor(),
            (b"", b'8') => self.t.restore_cursor(),
            (b"", b'M') => {
                // RI reverse index
                if self.t.cursor.row == self.t.scroll_top {
                    self.t.scroll_down(1);
                } else {
                    self.t.cursor.row = self.t.cursor.row.saturating_sub(1);
                }
            }
            (b"", b'D') => {
                // IND
                self.t.newline();
            }
            (b"", b'E') => {
                // NEL
                self.t.cursor.col = 0;
                self.t.newline();
            }
            (b"", b'c') => {
                // RIS reset
                let cols = self.t.cols;
                let rows = self.t.rows;
                *self.t = Terminal::new(cols, rows);
            }
            _ => {}
        }
    }
}

impl<'a> Performer<'a> {
    fn handle_sgr(&mut self, params: &Params) {
        // Flatten params
        let mut vals: Vec<u16> = Vec::new();
        for group in params.iter() {
            if group.is_empty() {
                vals.push(0);
            }
            for v in group.iter() {
                vals.push(*v);
            }
        }
        if vals.is_empty() {
            vals.push(0);
        }
        let mut i = 0;
        while i < vals.len() {
            let v = vals[i];
            match v {
                0 => {
                    self.t.fg = self.t.default_fg;
                    self.t.bg = self.t.default_bg;
                    self.t.bold = false;
                    self.t.dim = false;
                    self.t.italic = false;
                    self.t.underline = false;
                    self.t.inverse = false;
                }
                1 => self.t.bold = true,
                2 => self.t.dim = true,
                3 => self.t.italic = true,
                4 => self.t.underline = true,
                7 => self.t.inverse = true,
                22 => {
                    self.t.bold = false;
                    self.t.dim = false;
                }
                23 => self.t.italic = false,
                24 => self.t.underline = false,
                27 => self.t.inverse = false,
                30..=37 => self.t.fg = ansi_color((v - 30) as u8),
                38 => {
                    if vals.get(i + 1) == Some(&5) {
                        if let Some(&n) = vals.get(i + 2) {
                            self.t.fg = ansi_color(n as u8);
                            i += 2;
                        }
                    } else if vals.get(i + 1) == Some(&2) {
                        let r = vals.get(i + 2).copied().unwrap_or(0) as u8;
                        let g = vals.get(i + 3).copied().unwrap_or(0) as u8;
                        let b = vals.get(i + 4).copied().unwrap_or(0) as u8;
                        self.t.fg = Color::rgb(r, g, b);
                        i += 4;
                    }
                }
                39 => self.t.fg = self.t.default_fg,
                40..=47 => self.t.bg = ansi_color((v - 40) as u8),
                48 => {
                    if vals.get(i + 1) == Some(&5) {
                        if let Some(&n) = vals.get(i + 2) {
                            self.t.bg = ansi_color(n as u8);
                            i += 2;
                        }
                    } else if vals.get(i + 1) == Some(&2) {
                        let r = vals.get(i + 2).copied().unwrap_or(0) as u8;
                        let g = vals.get(i + 3).copied().unwrap_or(0) as u8;
                        let b = vals.get(i + 4).copied().unwrap_or(0) as u8;
                        self.t.bg = Color::rgb(r, g, b);
                        i += 4;
                    }
                }
                49 => self.t.bg = self.t.default_bg,
                90..=97 => self.t.fg = ansi_color((v - 90 + 8) as u8),
                100..=107 => self.t.bg = ansi_color((v - 100 + 8) as u8),
                _ => {}
            }
            i += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prints_basic_text() {
        let mut t = Terminal::new(10, 3);
        t.advance_bytes(b"hello");
        let lines = t.visible_lines();
        let s: String = lines[0].0.iter().map(|c| c.c).collect();
        assert!(s.starts_with("hello"));
        assert_eq!(t.cursor.col, 5);
        assert_eq!(t.cursor.row, 0);
    }

    #[test]
    fn newline_and_carriage_return() {
        let mut t = Terminal::new(10, 3);
        t.advance_bytes(b"hi\r\nthere");
        let l0: String = t.visible_lines()[0].0.iter().map(|c| c.c).collect();
        let l1: String = t.visible_lines()[1].0.iter().map(|c| c.c).collect();
        assert!(l0.starts_with("hi"));
        assert!(l1.starts_with("there"));
        assert_eq!(t.cursor.row, 1);
    }

    #[test]
    fn clear_resets_screen_and_cursor() {
        let mut t = Terminal::new(10, 3);
        t.advance_bytes(b"hello");
        t.scroll_view_up(0);
        t.clear();
        let l0: String = t.visible_lines()[0].0.iter().map(|c| c.c).collect();
        assert_eq!(l0, "          ");
        assert_eq!(t.cursor.row, 0);
        assert_eq!(t.cursor.col, 0);
        assert_eq!(t.scroll_offset, 0);
    }

    #[test]
    fn resize_keeps_content() {
        let mut t = Terminal::new(5, 2);
        t.advance_bytes(b"abc");
        t.resize(8, 3);
        let l0: String = t.visible_lines()[0].0.iter().map(|c| c.c).collect();
        assert!(l0.starts_with("abc"));
        assert_eq!(t.cols, 8);
        assert_eq!(t.rows, 3);
    }

    #[test]
    fn sgr_sets_truecolor_and_reset() {
        let mut t = Terminal::new(10, 2);
        t.advance_bytes(b"\x1b[38;2;1;2;3mA\x1b[0mB");
        let lines = t.visible_lines();
        let a = lines[0].0[0];
        let b = lines[0].0[1];
        assert_eq!(a.c, 'A');
        assert_eq!(a.fg, Color::rgb(1, 2, 3));
        assert_eq!(b.c, 'B');
        assert_eq!(b.fg, t.default_fg);
    }

    #[test]
    fn cursor_movement_csi() {
        let mut t = Terminal::new(10, 4);
        t.advance_bytes(b"\x1b[2;3H"); // row 2, col 3 (1-based)
        assert_eq!(t.cursor.row, 1);
        assert_eq!(t.cursor.col, 2);
    }
}
