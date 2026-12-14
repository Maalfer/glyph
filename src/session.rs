use crate::terminal::{Cell, MouseEncoding, MouseMode, Terminal};
use eframe::egui::{Key, Modifiers};
use std::path::PathBuf;

pub fn encode_ctrl_letter(letter: char, modifiers: Modifiers, kitty_flags: u16) -> Vec<u8> {
    let lower = letter.to_ascii_lowercase();
    if kitty_flags & 1 != 0 {
        let m: u8 = 1
            + u8::from(modifiers.shift)
            + 2 * u8::from(modifiers.alt)
            + 4 * u8::from(modifiers.ctrl);
        return format!("\x1b[{};{}u", lower as u32, m).into_bytes();
    }
    let byte = (lower as u8).saturating_sub(b'a') + 1;
    if modifiers.alt {
        vec![0x1b, byte]
    } else {
        vec![byte]
    }
}

pub fn encode_key_event(
    key: Key,
    modifiers: Modifiers,
    app_cursor: bool,
    kitty_flags: u16,
    modify_other_keys: u8,
) -> Option<Vec<u8>> {
    if modifiers.ctrl && modifiers.shift && (key == Key::C || key == Key::V) {
        return None;
    }

    // xterm modifier parameter: 1 + shift + alt*2 + ctrl*4
    let m: u8 = 1
        + u8::from(modifiers.shift)
        + 2 * u8::from(modifiers.alt)
        + 4 * u8::from(modifiers.ctrl);

    // CSI-capable keys: (first parameter, final byte)
    let csi: Option<(u8, u8)> = match key {
        Key::ArrowUp => Some((1, b'A')),
        Key::ArrowDown => Some((1, b'B')),
        Key::ArrowRight => Some((1, b'C')),
        Key::ArrowLeft => Some((1, b'D')),
        Key::Home => Some((1, b'H')),
        Key::End => Some((1, b'F')),
        Key::Insert => Some((2, b'~')),
        Key::Delete => Some((3, b'~')),
        Key::PageUp => Some((5, b'~')),
        Key::PageDown => Some((6, b'~')),
        Key::F1 => Some((1, b'P')),
        Key::F2 => Some((1, b'Q')),
        Key::F3 => Some((1, b'R')),
        Key::F4 => Some((1, b'S')),
        Key::F5 => Some((15, b'~')),
        Key::F6 => Some((17, b'~')),
        Key::F7 => Some((18, b'~')),
        Key::F8 => Some((19, b'~')),
        Key::F9 => Some((20, b'~')),
        Key::F10 => Some((21, b'~')),
        Key::F11 => Some((23, b'~')),
        Key::F12 => Some((24, b'~')),
        _ => None,
    };

    if let Some((p, fin)) = csi {
        if m == 1 {
            let seq: &[u8] = match key {
                Key::ArrowUp => {
                    if app_cursor {
                        b"\x1bOA"
                    } else {
                        b"\x1b[A"
                    }
                }
                Key::ArrowDown => {
                    if app_cursor {
                        b"\x1bOB"
                    } else {
                        b"\x1b[B"
                    }
                }
                Key::ArrowRight => {
                    if app_cursor {
                        b"\x1bOC"
                    } else {
                        b"\x1b[C"
                    }
                }
                Key::ArrowLeft => {
                    if app_cursor {
                        b"\x1bOD"
                    } else {
                        b"\x1b[D"
                    }
                }
                Key::Home => {
                    if app_cursor {
                        b"\x1bOH"
                    } else {
                        b"\x1b[H"
                    }
                }
                Key::End => {
                    if app_cursor {
                        b"\x1bOF"
                    } else {
                        b"\x1b[F"
                    }
                }
                Key::Insert => b"\x1b[2~",
                Key::Delete => b"\x1b[3~",
                Key::PageUp => b"\x1b[5~",
                Key::PageDown => b"\x1b[6~",
                Key::F1 => b"\x1bOP",
                Key::F2 => b"\x1bOQ",
                Key::F3 => b"\x1bOR",
                Key::F4 => b"\x1bOS",
                Key::F5 => b"\x1b[15~",
                Key::F6 => b"\x1b[17~",
                Key::F7 => b"\x1b[18~",
                Key::F8 => b"\x1b[19~",
                Key::F9 => b"\x1b[20~",
                Key::F10 => b"\x1b[21~",
                Key::F11 => b"\x1b[23~",
                Key::F12 => b"\x1b[24~",
                _ => return None,
            };
            return Some(seq.to_vec());
        }
        return Some(format!("\x1b[{};{}{}", p, m, fin as char).into_bytes());
    }

    // Enter / Backspace / Tab / Escape with Kitty / modifyOtherKeys support
    match key {
        Key::Enter => {
            if m == 1 {
                return Some(b"\r".to_vec());
            }
            if kitty_flags & 1 != 0 {
                return Some(format!("\x1b[13;{m}u").into_bytes());
            }
            if modifiers.alt && !modifiers.ctrl && !modifiers.shift {
                return Some(b"\x1b\r".to_vec());
            }
            if modify_other_keys >= 1 {
                return Some(format!("\x1b[27;{m};13~").into_bytes());
            }
            return Some(if modifiers.alt {
                b"\x1b\r".to_vec()
            } else {
                b"\r".to_vec()
            });
        }
        Key::Backspace => {
            if m == 1 {
                return Some(vec![0x7f]);
            }
            if kitty_flags & 1 != 0 {
                return Some(format!("\x1b[127;{m}u").into_bytes());
            }
            if modifiers.ctrl && !modifiers.alt {
                return Some(vec![0x08]);
            }
            if modifiers.alt {
                return Some(vec![0x1b, 0x7f]);
            }
            return Some(vec![0x7f]);
        }
        Key::Tab => {
            if modifiers.shift && !modifiers.ctrl && !modifiers.alt {
                return Some(b"\x1b[Z".to_vec());
            }
            if (modifiers.ctrl || modifiers.alt) && kitty_flags & 1 != 0 {
                return Some(format!("\x1b[9;{m}u").into_bytes());
            }
            if modifiers.alt {
                return Some(b"\x1b\t".to_vec());
            }
            return Some(b"\t".to_vec());
        }
        Key::Escape => {
            if kitty_flags & 1 != 0 {
                if m == 1 {
                    return Some(b"\x1b[27u".to_vec());
                }
                return Some(format!("\x1b[27;{m}u").into_bytes());
            }
            return Some(if modifiers.alt {
                vec![0x1b, 0x1b]
            } else {
                vec![0x1b]
            });
        }
        _ => {}
    }

    // Ctrl combos
    if modifiers.ctrl {
        if kitty_flags & 1 != 0 {
            if let Some(cp) = key_codepoint(key) {
                return Some(format!("\x1b[{cp};{m}u").into_bytes());
            }
        }
        if let Some(b) = ctrl_byte(key) {
            let mut out = Vec::with_capacity(2);
            if modifiers.alt {
                out.push(0x1b);
            }
            out.push(b);
            return Some(out);
        }
    }

    // Alt / Meta + printable key
    if modifiers.alt && !modifiers.ctrl {
        if let Some(c) = meta_char(key, modifiers.shift) {
            if kitty_flags & 1 != 0 {
                let cp = (c as char).to_ascii_lowercase() as u32;
                return Some(format!("\x1b[{cp};{m}u").into_bytes());
            }
            return Some(vec![0x1b, c]);
        }
    }

    None
}

fn key_codepoint(key: Key) -> Option<u32> {
    meta_char(key, false).map(|b| b as u32)
}

fn ctrl_byte(key: Key) -> Option<u8> {
    let byte = match key {
        Key::A => 0x01,
        Key::B => 0x02,
        Key::C => 0x03,
        Key::D => 0x04,
        Key::E => 0x05,
        Key::F => 0x06,
        Key::G => 0x07,
        Key::H => 0x08,
        Key::I => 0x09,
        Key::J => 0x0a,
        Key::K => 0x0b,
        Key::L => 0x0c,
        Key::M => 0x0d,
        Key::N => 0x0e,
        Key::O => 0x0f,
        Key::P => 0x10,
        Key::Q => 0x11,
        Key::R => 0x12,
        Key::S => 0x13,
        Key::T => 0x14,
        Key::U => 0x15,
        Key::V => 0x16,
        Key::W => 0x17,
        Key::X => 0x18,
        Key::Y => 0x19,
        Key::Z => 0x1a,
        Key::OpenBracket => 0x1b,
        Key::Backslash => 0x1c,
        Key::CloseBracket => 0x1d,
        Key::Slash => 0x1f,
        Key::Space => 0x00,
        Key::Num2 => 0x00,
        Key::Num3 => 0x1b,
        Key::Num4 => 0x1c,
        Key::Num5 => 0x1d,
        Key::Num6 => 0x1e,
        Key::Num7 => 0x1f,
        Key::Num8 => 0x7f,
        Key::Backspace => 0x08,
        _ => return None,
    };
    Some(byte)
}

fn meta_char(key: Key, shift: bool) -> Option<u8> {
    let c = match key {
        Key::A => if shift { 'A' } else { 'a' },
        Key::B => if shift { 'B' } else { 'b' },
        Key::C => if shift { 'C' } else { 'c' },
        Key::D => if shift { 'D' } else { 'd' },
        Key::E => if shift { 'E' } else { 'e' },
        Key::F => if shift { 'F' } else { 'f' },
        Key::G => if shift { 'G' } else { 'g' },
        Key::H => if shift { 'H' } else { 'h' },
        Key::I => if shift { 'I' } else { 'i' },
        Key::J => if shift { 'J' } else { 'j' },
        Key::K => if shift { 'K' } else { 'k' },
        Key::L => if shift { 'L' } else { 'l' },
        Key::M => if shift { 'M' } else { 'm' },
        Key::N => if shift { 'N' } else { 'n' },
        Key::O => if shift { 'O' } else { 'o' },
        Key::P => if shift { 'P' } else { 'p' },
        Key::Q => if shift { 'Q' } else { 'q' },
        Key::R => if shift { 'R' } else { 'r' },
        Key::S => if shift { 'S' } else { 's' },
        Key::T => if shift { 'T' } else { 't' },
        Key::U => if shift { 'U' } else { 'u' },
        Key::V => if shift { 'V' } else { 'v' },
        Key::W => if shift { 'W' } else { 'w' },
        Key::X => if shift { 'X' } else { 'x' },
        Key::Y => if shift { 'Y' } else { 'y' },
        Key::Z => if shift { 'Z' } else { 'z' },
        Key::Num0 => '0',
        Key::Num1 => '1',
        Key::Num2 => '2',
        Key::Num3 => '3',
        Key::Num4 => '4',
        Key::Num5 => '5',
        Key::Num6 => '6',
        Key::Num7 => '7',
        Key::Num8 => '8',
        Key::Num9 => '9',
        Key::Minus => '-',
        Key::Plus | Key::Equals => '=',
        Key::Comma => ',',
        Key::Period => '.',
        Key::Slash => '/',
        Key::Semicolon => ';',
        Key::Quote => '\'',
        Key::Backtick => '`',
        Key::OpenBracket => '[',
        Key::CloseBracket => ']',
        Key::Backslash => '\\',
        Key::Space => ' ',
        _ => return None,
    };
    Some(c as u8)
}

pub fn encode_mouse_event(
    mode: MouseMode,
    encoding: MouseEncoding,
    button: u8,
    col: usize,
    row: usize,
    pressed: bool,
    motion: bool,
    modifiers: Modifiers,
) -> Option<Vec<u8>> {
    if mode == MouseMode::None {
        return None;
    }
    if mode == MouseMode::X10 && (!pressed || motion || button >= 64) {
        return None;
    }
    if motion && !matches!(mode, MouseMode::ButtonEvent | MouseMode::AnyEvent) {
        return None;
    }

    let mut cb = button;
    if mode != MouseMode::X10 {
        if modifiers.shift {
            cb |= 4;
        }
        if modifiers.alt {
            cb |= 8;
        }
        if modifiers.ctrl {
            cb |= 16;
        }
    }
    if motion {
        cb |= 32;
    }

    let cx = col + 1;
    let cy = row + 1;

    match encoding {
        MouseEncoding::Sgr => {
            let final_ch = if pressed || motion || button >= 64 {
                'M'
            } else {
                'm'
            };
            Some(format!("\x1b[<{cb};{cx};{cy}{final_ch}").into_bytes())
        }
        MouseEncoding::Urxvt => {
            let b = if !pressed && !motion && button < 64 {
                3 + (cb & !3)
            } else {
                cb
            };
            Some(format!("\x1b[{};{};{}M", b + 32, cx, cy).into_bytes())
        }
        MouseEncoding::Utf8 => {
            let b = if !pressed && !motion && button < 64 {
                3 + (cb & !3)
            } else {
                cb
            };
            let mut s = String::from("\x1b[M");
            s.push(char::from_u32((b as u32 + 32).min(2047))?);
            s.push(char::from_u32((cx as u32 + 32).min(2047))?);
            s.push(char::from_u32((cy as u32 + 32).min(2047))?);
            Some(s.into_bytes())
        }
        MouseEncoding::Default => {
            let b = if !pressed && !motion && button < 64 {
                3 + (cb & !3)
            } else {
                cb
            };
            if cx > 223 || cy > 223 {
                return None;
            }
            Some(vec![0x1b, b'[', b'M', b + 32, (cx + 32) as u8, (cy + 32) as u8])
        }
    }
}

pub fn word_range_at(line: &[Cell], col: usize) -> (usize, usize) {
    if line.is_empty() || col >= line.len() {
        return (col, col);
    }
    let is_word = |c: char| {
        c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | '/' | ':' | '@' | '~' | '+')
    };
    let mut c = col;
    if line[c].width == 0 && c > 0 {
        c -= 1;
    }
    if !is_word(line[c].c) {
        return (c, c);
    }
    let mut start = c;
    while start > 0 && (line[start - 1].width == 0 || is_word(line[start - 1].c)) {
        start -= 1;
    }
    let mut end = c;
    while end + 1 < line.len() && (line[end + 1].width == 0 || is_word(line[end + 1].c)) {
        end += 1;
    }
    (start, end)
}

/// Range (both ends inclusive) of a line's content for triple-click
/// line selection: the whole trimmed line **excluding the prompt**.
///
/// Prompt detection, in order:
/// 1. OSC 133 zones: cells printed inside a prompt zone (`Cell::prompt`,
///    emitted by Glyph's own shell integration) are prompt; the content
///    starts right after the last one. Exact, no guessing.
/// 2. Prompt arrow markers (`❯`, `➜`, `›`, `»` — Glyph's own prompt
///    styles and many custom prompts), plus an optional `$`/`%`/`#`
///    right after the arrow.
/// 3. PowerShell-style `PS ...> ` prompts and fish-style
///    `user@host ~/path> ` prompts.
/// 4. The first `$ `/`% `/`# ` prompt suffix in the line.
/// 5. Fallback: first non-blank cell (plain output lines).
///
/// A line that is entirely prompt (e.g. the first line of a two-line
/// prompt, with nothing typed yet) falls back to the trimmed line, so
/// triple-clicking it still selects its visible content.
pub fn line_content_range(line: &[Cell]) -> (usize, usize) {
    if line.is_empty() {
        return (0, 0);
    }
    let Some(end) = line.iter().rposition(|c| c.c != ' ') else {
        return (0, 0);
    };
    match prompt_content_start(line, end) {
        Some(s) if s <= end => (s, end),
        _ => {
            let first = line.iter().position(|c| c.c != ' ').unwrap_or(0);
            (first, end)
        }
    }
}

/// First content column after the prompt on a line whose last
/// non-blank cell is `end`, per the detection order documented on
/// `line_content_range`. Returns `Some(s)` with `s > end` when the line
/// is prompt-only (nothing typed yet), and `None` when no prompt was
/// detected at all.
pub fn prompt_content_start(line: &[Cell], end: usize) -> Option<usize> {
    let skip_spaces = |mut i: usize| {
        while i <= end && line[i].c == ' ' {
            i += 1;
        }
        i
    };

    // 1. OSC 133 prompt zone.
    if let Some(last_prompt) = line.iter().rposition(|c| c.prompt) {
        return Some(last_prompt + 1);
    }

    // 2. Arrow prompt markers.
    for (i, cell) in line.iter().enumerate().take(end + 1) {
        let prev_ok = i == 0
            || matches!(line[i - 1].c, ' ' | '─' | '╰' | '└' | '>' | ':');
        if prev_ok && matches!(cell.c, '❯' | '➜' | '›' | '»') {
            let mut s = skip_spaces(i + 1);
            // Skip a trailing "$ " style marker right after the arrow.
            if s < end
                && matches!(line[s].c, '$' | '%' | '#')
                && line[s + 1].c == ' '
            {
                s = skip_spaces(s + 2);
            }
            return Some(s);
        }
    }

    // 3. PowerShell `PS C:\path> command`.
    if line.len() >= 3 && line[0].c == 'P' && line[1].c == 'S' && line[2].c == ' ' {
        for i in 2..=end {
            if line[i].c == '>' && (i + 1 > end || line[i + 1].c == ' ') {
                return Some(skip_spaces(i + 1));
            }
        }
    }

    // 3b. Fish-style `user@host ~/path> command`.
    for i in 0..end {
        if line[i].c == '>'
            && line[i + 1].c == ' '
            && line[..i].iter().any(|c| c.c == '@')
        {
            return Some(skip_spaces(i + 2));
        }
    }

    // 4. First `$ `/`% `/`# ` prompt suffix. Requiring the trailing
    //    space keeps `$HOME`-style variables from matching.
    for i in 0..end {
        if matches!(line[i].c, '$' | '%' | '#') && line[i + 1].c == ' ' {
            return Some(skip_spaces(i + 2));
        }
    }

    None
}

/// Text of the shell input line ending at `row` (the cursor row),
/// prompt excluded. Wrapped logical lines are reassembled by walking
/// back over visual rows whose last cell is non-blank (i.e. full rows
/// the shell wrapped onto the next row). Used to resync Glyph's local
/// line mirror after the shell navigates its own history with ↑/↓, so
/// suggestions and the recorded history match what the shell displays.
pub fn input_line_text(term: &Terminal, row: usize) -> String {
    let row = row.min(term.rows.saturating_sub(1));
    let mut start = row;
    while start > 0 {
        let prev = &term.screen[start - 1];
        if prev.last().map(|c| c.c != ' ').unwrap_or(false) {
            start -= 1;
        } else {
            break;
        }
    }
    let mut out = String::new();
    for r in start..=row {
        let line = &term.screen[r];
        let Some(e) = line.iter().rposition(|c| c.c != ' ') else {
            continue;
        };
        // Prompt-only segment (nothing typed on it): contributes no
        // input text. Otherwise the detected content start, or the
        // first non-blank cell when no prompt was detected.
        let s = match prompt_content_start(line, e) {
            Some(s) if s <= e => s,
            Some(_) => continue,
            None => line.iter().position(|c| c.c != ' ').unwrap_or(e),
        };
        for cell in &line[s..=e] {
            cell.push_text(&mut out);
        }
    }
    out
}

pub fn url_at_cell(term: &Terminal, row: usize, col: usize) -> Option<String> {
    let lines = term.visible_lines();
    let line = &lines.get(row)?.0;
    let cell = line.get(col)?;
    if cell.hyperlink_id > 0 {
        if let Some(uri) = term.hyperlinks.get((cell.hyperlink_id - 1) as usize) {
            return Some(uri.clone());
        }
    }
    let row_str: String = line
        .iter()
        .map(|c| if c.width == 0 { '\0' } else { c.c })
        .collect();
    // Build byte-offset -> col mapping (1 char per non-spacer cell)
    let mut col_starts: Vec<usize> = Vec::with_capacity(line.len());
    let mut byte_idx = 0usize;
    for ch in row_str.chars() {
        col_starts.push(byte_idx);
        byte_idx += ch.len_utf8();
    }
    let target_byte = *col_starts.get(col)?;
    for scheme in ["https://", "http://"] {
        let mut search_from = 0usize;
        while let Some(rel) = row_str[search_from..].find(scheme) {
            let start = search_from + rel;
            let mut end = row_str.len();
            for (off, ch) in row_str[start..].char_indices() {
                if ch.is_whitespace() || ch == '\0' || matches!(ch, '<' | '>' | '"' | '`') {
                    end = start + off;
                    break;
                }
            }
            let mut url = &row_str[start..end];
            url = url.trim_end_matches(|c| matches!(c, '.' | ',' | ';' | ':' | ')' | ']' | '}' | '\'' | '"'));
            let trimmed_end = start + url.len();
            if target_byte >= start && target_byte < trimmed_end && url.len() > scheme.len() {
                return Some(url.to_string());
            }
            search_from = start + scheme.len();
        }
    }
    None
}

pub fn open_external_url(url: &str) {
    // Only allow http:// and https:// (file:// could expose local files).
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return;
    }
    if url.chars().any(|c| c.is_control()) {
        return;
    }
    #[cfg(target_os = "linux")]
    {
        // Use absolute path to xdg-open to prevent PATH hijacking
        let xdg_open = "/usr/bin/xdg-open";
        if std::path::Path::new(xdg_open).exists() {
            let _ = std::process::Command::new(xdg_open).arg(url).spawn();
        }
    }
    #[cfg(target_os = "macos")]
    {
        // Use absolute path to open to prevent PATH hijacking
        let open_cmd = "/usr/bin/open";
        if std::path::Path::new(open_cmd).exists() {
            let _ = std::process::Command::new(open_cmd).arg(url).spawn();
        }
    }
    #[cfg(target_os = "windows")]
    {
        // Use shell execute to prevent command injection
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn();
    }
}

pub fn shell_escape_paths(paths: &[PathBuf]) -> String {
    paths
        .iter()
        .map(|p| {
            let s = p.to_string_lossy();
            if s.chars().all(|c| {
                c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '_' | '-' | ':' | '~')
            }) {
                s.into_owned()
            } else {
                let escaped = s.replace('\'', "'\\''");
                format!("'{escaped}'")
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn read_primary_selection_text() -> Option<String> {
    #[cfg(target_os = "linux")]
    {
        // Use absolute paths to prevent PATH hijacking.
        let candidates: [(&str, &[&str]); 3] = [
            ("/usr/bin/wl-paste", &["--primary", "--no-newline"]),
            ("/usr/bin/xclip", &["-selection", "primary", "-o"]),
            ("/usr/bin/xsel", &["--primary", "--output"]),
        ];
        for (cmd, args) in candidates {
            if std::path::Path::new(cmd).exists() {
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
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kitty_and_modify_other_keys_enter_escape() {
        let shift = Modifiers::SHIFT;
        let alt = Modifiers::ALT;
        let none = Modifiers::NONE;

        // Legacy
        assert_eq!(
            encode_key_event(Key::Enter, none, false, 0, 0),
            Some(b"\r".to_vec())
        );
        assert_eq!(
            encode_key_event(Key::Enter, alt, false, 0, 0),
            Some(b"\x1b\r".to_vec())
        );
        assert_eq!(
            encode_key_event(Key::Backspace, alt, false, 0, 0),
            Some(vec![0x1b, 0x7f])
        );

        // modifyOtherKeys
        assert_eq!(
            encode_key_event(Key::Enter, shift, false, 0, 2),
            Some(b"\x1b[27;2;13~".to_vec())
        );

        // Kitty keyboard protocol (flags = 5 -> bit 1 set)
        assert_eq!(
            encode_key_event(Key::Enter, shift, false, 5, 0),
            Some(b"\x1b[13;2u".to_vec())
        );
        assert_eq!(
            encode_key_event(Key::Escape, none, false, 5, 0),
            Some(b"\x1b[27u".to_vec())
        );
        assert_eq!(
            encode_ctrl_letter('x', Modifiers::CTRL, 5),
            b"\x1b[120;5u".to_vec()
        );
        assert_eq!(
            encode_ctrl_letter('c', Modifiers::CTRL, 0),
            vec![0x03]
        );
    }

    #[test]
    fn sgr_mouse_encoding_press_release_wheel() {
        assert_eq!(
            encode_mouse_event(
                MouseMode::Normal,
                MouseEncoding::Sgr,
                0,
                9,
                4,
                true,
                false,
                Modifiers::NONE
            ),
            Some(b"\x1b[<0;10;5M".to_vec())
        );
        assert_eq!(
            encode_mouse_event(
                MouseMode::Normal,
                MouseEncoding::Sgr,
                0,
                9,
                4,
                false,
                false,
                Modifiers::NONE
            ),
            Some(b"\x1b[<0;10;5m".to_vec())
        );
        assert_eq!(
            encode_mouse_event(
                MouseMode::Normal,
                MouseEncoding::Sgr,
                64,
                0,
                0,
                true,
                false,
                Modifiers::NONE
            ),
            Some(b"\x1b[<64;1;1M".to_vec())
        );
    }

    #[test]
    fn url_detection_and_shell_escaping() {
        let mut t = Terminal::new(40, 2);
        t.advance_bytes(b"see https://example.com/foo?a=1. ok");
        assert_eq!(
            url_at_cell(&t, 0, 10),
            Some("https://example.com/foo?a=1".to_string())
        );
        assert_eq!(url_at_cell(&t, 0, 0), None);

        let escaped = shell_escape_paths(&[
            PathBuf::from("/tmp/plain.png"),
            PathBuf::from("/home/user/my file.png"),
        ]);
        assert_eq!(escaped, "/tmp/plain.png '/home/user/my file.png'");
    }

    #[test]
    fn line_content_range_excludes_prompt() {
        fn range_of(input: &[u8], cols: usize) -> (usize, usize, String) {
            let mut t = Terminal::new(cols, 2);
            t.advance_bytes(input);
            let lines = t.visible_lines();
            let line = &lines[0].0;
            let (s, e) = line_content_range(line);
            let text: String = line[s..=e].iter().map(|c| c.c).collect();
            (s, e, text)
        }

        // OSC 133 marked prompt: exact boundary.
        let (_, _, text) = range_of(
            b"\x1b]133;A\x07mario@host ~/p $ \x1b]133;B\x07ls -la  ",
            40,
        );
        assert_eq!(text, "ls -la");

        // Glyph box-arrow prompt line (no OSC marks).
        let (_, _, text) = range_of("\u{2570}\u{2500}\u{276F} git status  ".as_bytes(), 40);
        assert_eq!(text, "git status");

        // Plain "$ " prompt heuristic.
        let (_, _, text) = range_of(b"mario@host:~/proj$ make test ", 40);
        assert_eq!(text, "make test");

        // PowerShell-style prompt.
        let (_, _, text) = range_of(b"PS C:\\Users\\mario> dir ", 40);
        assert_eq!(text, "dir");

        // Fish-style prompt.
        let (_, _, text) = range_of(b"mario@mac ~/proj> ls -la ", 40);
        assert_eq!(text, "ls -la");

        // Plain output line: trimmed whole line.
        let (s, _, text) = range_of(b"   hello world   ", 40);
        assert_eq!(s, 3);
        assert_eq!(text, "hello world");

        // Entirely a prompt (nothing typed yet): falls back to the
        // trimmed prompt line instead of an empty selection.
        let (_, _, text) = range_of(
            "\u{256D}\u{2500}  mario@host  ~/proj".as_bytes(),
            40,
        );
        assert_eq!(text, "\u{256D}\u{2500}  mario@host  ~/proj");

        // input_line_text reassembles a wrapped input line (prompt on
        // the first visual row only).
        let mut t = Terminal::new(20, 5);
        let mut input = String::from("\u{276F} ");
        input.push_str(&"a".repeat(45));
        t.advance_bytes(input.as_bytes());
        assert_eq!(input_line_text(&t, t.cursor.row), "a".repeat(45));
        // Fresh prompt line: empty.
        let mut t2 = Terminal::new(20, 3);
        t2.advance_bytes("\u{276F} ".as_bytes());
        assert_eq!(input_line_text(&t2, t2.cursor.row), "");

        // Blank line.
        let (s, e, _) = range_of(b"    ", 40);
        let mut t = Terminal::new(40, 2);
        t.advance_bytes(b"    ");
        let lines = t.visible_lines();
        assert_eq!(line_content_range(&lines[0].0), (s, e));
        assert_eq!(lines[0].0[s].c, ' ');
    }
}
