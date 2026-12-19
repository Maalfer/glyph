//! Text selection: cell math, selection text extraction and clipboard reads.

use super::keys::key_to_bytes;
use super::panes::CellPos;
use crate::terminal::{Cell, Terminal};
use eframe::egui::{self, Key, Modifiers};

/// True when the cells the ghost suggestion would cover already hold text.
pub(super) fn ghost_overlaps_text(line: &[Cell], start_col: usize, chars: usize) -> bool {
    if chars == 0 {
        return false;
    }
    let end = (start_col + chars).min(line.len());
    (start_col..end).any(|i| line[i].c != ' ')
}

pub(super) fn pos_to_cell(
    pos: egui::Pos2,
    origin: egui::Pos2,
    cell_w: f32,
    cell_h: f32,
    cols: usize,
    rows: usize,
) -> CellPos {
    let col = ((pos.x - origin.x) / cell_w).floor() as isize;
    let row = ((pos.y - origin.y) / cell_h).floor() as isize;
    let col = col.clamp(0, cols.saturating_sub(1) as isize) as usize;
    let row = row.clamp(0, rows.saturating_sub(1) as isize) as usize;
    CellPos { row, col }
}
/// Keystrokes that delete `[sel_start, sel_end]` (cell columns, inclusive)
/// from the shell's current input line: move the cursor to just past the
/// selection with arrow keys, then Backspace over it. The range is clamped
/// to the line content (prompt and trailing padding excluded) so the
/// backspaces can never eat characters before the selection. Counts are
/// in characters, not cells: wide glyphs occupy 2 cells but are one
/// buffer character / one arrow-key step. `None` when nothing would be
/// deleted.
pub(super) fn selection_deletion_payload(
    line: &[Cell],
    cursor_col: usize,
    sel_start: usize,
    sel_end: usize,
    app_cursor: bool,
) -> Option<String> {
    let (content_start, content_end) = crate::session::line_content_range(line);
    let sel_start = sel_start.max(content_start);
    let sel_end = sel_end.min(content_end);
    if sel_start > sel_end {
        return None;
    }
    let chars_between = |from: usize, to: usize| {
        let (from, to) = (from.min(line.len()), to.min(line.len()));
        if from >= to {
            0
        } else {
            line[from..to].iter().filter(|c| c.width > 0).count()
        }
    };
    let sel_chars = chars_between(sel_start, sel_end + 1);
    if sel_chars == 0 {
        return None;
    }
    let boundary = sel_end + 1;
    let mut bytes = String::new();
    let arrow = |key: Key, out: &mut String| {
        if let Some(seq) = key_to_bytes(key, Modifiers::NONE, app_cursor) {
            out.push_str(&String::from_utf8_lossy(&seq));
        }
    };
    if cursor_col < boundary {
        for _ in 0..chars_between(cursor_col, boundary) {
            arrow(Key::ArrowRight, &mut bytes);
        }
    } else if cursor_col > boundary {
        for _ in 0..chars_between(boundary, cursor_col) {
            arrow(Key::ArrowLeft, &mut bytes);
        }
    }
    for _ in 0..sel_chars {
        bytes.push('\u{7f}'); // DEL = Backspace for the shell
    }
    Some(bytes)
}
/// Prefix of an autosuggestion suffix up to and including the first
/// space after a word (fish-style Ctrl+→ acceptance), or the whole
/// suffix when it contains no such space.
pub(super) fn accept_word_prefix(suffix: &str) -> &str {
    let mut seen_non_space = false;
    for (i, c) in suffix.char_indices() {
        if c == ' ' {
            if seen_non_space {
                return &suffix[..=i];
            }
        } else {
            seen_non_space = true;
        }
    }
    suffix
}
pub(super) fn normalize_selection(a: CellPos, b: CellPos) -> (CellPos, CellPos) {
    if (a.row, a.col) <= (b.row, b.col) {
        (a, b)
    } else {
        (b, a)
    }
}

pub(super) fn selected_text(term: &Terminal, start: CellPos, end: CellPos) -> String {
    let (start, end) = normalize_selection(start, end);
    // Zero-clone view of the visible grid: extraction runs on every
    // drag-stop (and on every double-click with "copy on select"), so
    // cloning the whole visible grid per call was wasted work.
    let lines = term.visible_lines_ref();
    let mut out = String::new();
    let last_row = end.row.min(lines.len().saturating_sub(1));
    for (row, entry) in lines
        .iter()
        .enumerate()
        .take(last_row + 1)
        .skip(start.row)
    {
        let Some(line) = entry.0 else { continue };
        let c0 = if row == start.row { start.col } else { 0 };
        let c1 = if row == end.row {
            end.col.min(line.len().saturating_sub(1))
        } else {
            line.len().saturating_sub(1)
        };
        let mut s = String::new();
        if c0 <= c1 {
            for cell in &line[c0..=c1] {
                cell.push_text(&mut s);
            }
        }
        while s.ends_with(' ') {
            s.pop();
        }
        out.push_str(&s);
        if row != end.row {
            out.push('\n');
        }
    }
    out
}

pub(super) fn read_clipboard_text() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        if let Ok(out) = std::process::Command::new("pbpaste").output() {
            if out.status.success() {
                let text = String::from_utf8_lossy(&out.stdout).to_string();
                if !text.is_empty() {
                    return Some(text);
                }
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        // powershell Get-Clipboard is widely available
        let candidates: [(&str, &[&str]); 2] = [
            (
                "powershell",
                &["-NoProfile", "-Command", "Get-Clipboard -Raw"],
            ),
            ("pwsh", &["-NoProfile", "-Command", "Get-Clipboard -Raw"]),
        ];
        for (cmd, args) in candidates {
            if let Ok(out) = std::process::Command::new(cmd).args(args).output() {
                if out.status.success() {
                    let text = String::from_utf8_lossy(&out.stdout).to_string();
                    let text = text
                        .trim_end_matches('\r')
                        .trim_end_matches('\n')
                        .to_string();
                    if !text.is_empty() {
                        return Some(text);
                    }
                }
            }
        }
    }

    #[cfg(target_os = "linux")]
    {
        let candidates: [(&str, &[&str]); 3] = [
            ("wl-paste", &["--no-newline"]),
            ("xclip", &["-selection", "clipboard", "-o"]),
            ("xsel", &["--clipboard", "--output"]),
        ];
        for (cmd, args) in candidates {
            if let Ok(out) = std::process::Command::new(cmd).args(args).output() {
                if out.status.success() {
                    let text = String::from_utf8_lossy(&out.stdout).to_string();
                    if !text.is_empty() {
                        return Some(text);
                    }
                }
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accept_word_prefix_takes_next_word() {
        assert_eq!(accept_word_prefix("t status"), "t ");
        assert_eq!(accept_word_prefix(" status --short"), " status ");
        assert_eq!(accept_word_prefix(" status"), " status");
        assert_eq!(accept_word_prefix("abc"), "abc");
        assert_eq!(accept_word_prefix(""), "");
        assert_eq!(accept_word_prefix("  two words"), "  two ");
    }
    #[test]
    fn selection_deletion_payload_cases() {
        fn cells(text: &str) -> Vec<Cell> {
            text.chars()
                .map(|c| Cell { c, ..Default::default() })
                .collect()
        }
        // Whole line selected (incl. prompt cells in range): clamped to
        // content, cursor already at end -> pure backspaces.
        let line = cells("\u{276F} ls -la");
        assert_eq!(
            selection_deletion_payload(&line, 8, 0, 99, false).as_deref(),
            Some("\u{7f}\u{7f}\u{7f}\u{7f}\u{7f}\u{7f}")
        );
        // Cursor before the selection ("ls" at cols 2..=3, cursor at 2):
        // move right 2, then backspace 2.
        assert_eq!(
            selection_deletion_payload(&line, 2, 2, 3, false).as_deref(),
            Some("\x1b[C\x1b[C\u{7f}\u{7f}")
        );
        // Cursor after the selection (at end): move left over " -la" to
        // just past "ls", then backspace over it.
        assert_eq!(
            selection_deletion_payload(&line, 8, 2, 3, false).as_deref(),
            Some("\x1b[D\x1b[D\x1b[D\x1b[D\u{7f}\u{7f}")
        );
        // Selection over trailing padding only: nothing real to delete.
        let padded = cells("ls   ");
        assert_eq!(selection_deletion_payload(&padded, 2, 3, 4, false), None);

        // Wide char: one buffer character occupying two cells.
        let mut wide = cells("\u{276F} a\u{1F680}b");
        wide.insert(4, Cell { c: ' ', width: 0, ..Default::default() });
        wide[3].width = 2; // cols: ❯ ␣ a 🚀 spacer b
        // Cursor after 'b' (col 6), selection = rocket cells 3..=4:
        // left 1 (over 'b'), backspace 1 (the rocket).
        assert_eq!(
            selection_deletion_payload(&wide, 6, 3, 4, false).as_deref(),
            Some("\x1b[D\u{7f}")
        );
    }
    #[test]
    fn normalize_selection_orders_points() {
        let a = CellPos { row: 2, col: 5 };
        let b = CellPos { row: 1, col: 3 };
        let (s, e) = normalize_selection(a, b);
        assert_eq!(s, b);
        assert_eq!(e, a);
    }

    #[test]
    fn selected_text_extracts_range() {
        let mut t = Terminal::new(10, 2);
        t.advance_bytes(b"hello\r\nworld");
        let text = selected_text(&t, CellPos { row: 0, col: 1 }, CellPos { row: 1, col: 2 });
        assert_eq!(text, "ello\nwor");
    }
    #[test]
    fn ghost_overlaps_text_when_shell_drew_suggestion() {
        // zsh-autosuggestions ya dibujó "t autoremove" tras el "sudo ap" tecleado
        let mut t = Terminal::new(30, 1);
        t.advance_bytes(b"sudo apt autoremove");
        let line = &t.visible_lines()[0].0;
        // el ghost cubre desde cursor_col+1 (=7) en adelante
        assert!(ghost_overlaps_text(line, 7, 12));
    }

    #[test]
    fn ghost_renders_when_cells_after_cursor_are_blank() {
        let mut t = Terminal::new(30, 1);
        t.advance_bytes(b"ls");
        let line = &t.visible_lines()[0].0;
        // tras "ls" la fila está en blanco: el ghost sí puede dibujarse
        // el ghost cubre desde cursor_col+1 (=2) en adelante
        assert!(!ghost_overlaps_text(line, 2, 8));
        // sugerencia vacía nunca solapa
        assert!(!ghost_overlaps_text(line, 2, 0));
    }

    #[test]
    fn ghost_overlaps_text_clamps_to_line_bounds() {
        let mut t = Terminal::new(10, 1);
        t.advance_bytes(b"ab");
        let line = &t.visible_lines()[0].0;
        assert_eq!(line.len(), 10);
        // la sugerencia se recorta al final de la fila: solo se miran cols 2..10, en blanco
        assert!(!ghost_overlaps_text(line, 2, 20));
        // fila recortada/vacía nunca solapa
        assert!(!ghost_overlaps_text(&[], 0, 4));
    }
}
