//! Keyboard encoding: egui key events to terminal escape sequences.

use eframe::egui::{self, Key, Modifiers};

/// Whether an `egui::Event::Copy` command should copy the selection instead
/// of sending SIGINT.
///
/// On macOS egui-winit only emits `Event::Copy` for Cmd+C (plain Ctrl+C stays
/// a key event that reaches the PTY as `^C`), so it is always a copy. On
/// Windows/Linux both Ctrl+C and Ctrl+Shift+C become `Event::Copy`; only the
/// Shift variant copies (plus Windows Terminal's Ctrl+C-with-selection
/// convention and the dedicated Copy key, which carries no Ctrl).
pub(super) fn copy_event_is_copy(
    is_mac: bool,
    is_windows: bool,
    ctrl: bool,
    shift: bool,
    has_selection: bool,
) -> bool {
    if is_mac || shift || !ctrl {
        return true;
    }
    is_windows && has_selection
}

/// Keys that need terminal escape sequences instead of printable text.
pub(super) fn is_special_key(key: Key) -> bool {
    matches!(
        key,
        Key::Enter
            | Key::Backspace
            | Key::Tab
            | Key::Escape
            | Key::ArrowUp
            | Key::ArrowDown
            | Key::ArrowLeft
            | Key::ArrowRight
            | Key::Home
            | Key::End
            | Key::Insert
            | Key::Delete
            | Key::PageUp
            | Key::PageDown
            | Key::F1
            | Key::F2
            | Key::F3
            | Key::F4
            | Key::F5
            | Key::F6
            | Key::F7
            | Key::F8
            | Key::F9
            | Key::F10
            | Key::F11
            | Key::F12
    )
}

/// On macOS, Option composes printable characters (`Option+2` → `@` on
/// Spanish layouts). egui delivers the composed character as `Event::Text`,
/// so forwarding the Meta sequence for the same press would type it twice.
/// Keys without a composed character (arrows, F-keys, Enter…) still send
/// their escape sequences.
pub(super) fn option_composes_text(key: Key, modifiers: Modifiers) -> bool {
    cfg!(target_os = "macos")
        && modifiers.alt
        && !modifiers.ctrl
        && !modifiers.command
        && !modifiers.mac_cmd
        && !is_special_key(key)
}

/// Convert a smoothed scroll delta (in points) into whole terminal lines,
/// keeping the fractional remainder in `accum`. Trackpads report many tiny
/// per-frame deltas, so they must add up instead of rounding to a full line
/// on every frame.
pub(super) fn scroll_lines(accum: &mut f32, delta: f32, px_per_line: f32) -> usize {
    let px_per_line = px_per_line.max(1.0);
    if *accum * delta < 0.0 {
        // Direction changed: drop the stale remainder.
        *accum = 0.0;
    }
    *accum += delta;
    let lines = (*accum / px_per_line).trunc();
    if lines == 0.0 {
        return 0;
    }
    *accum -= lines * px_per_line;
    lines.abs() as usize
}

pub(super) fn key_to_bytes(key: Key, modifiers: Modifiers, app_cursor: bool) -> Option<Vec<u8>> {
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
            // Plain encodings (legacy forms)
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
        // Modified encoding: CSI p ; m <final>
        return Some(format!("\x1b[{};{}{}", p, m, fin as char).into_bytes());
    }

    // Ctrl combos (with or without shift / alt) -> C0 control bytes
    if modifiers.ctrl {
        if let Some(b) = ctrl_byte(key) {
            let mut out = Vec::with_capacity(2);
            if modifiers.alt {
                out.push(0x1b);
            }
            out.push(b);
            return Some(out);
        }
    }

    // Enter / Backspace / Tab / Escape (optionally Meta-prefixed)
    let base: Vec<u8> = match key {
        Key::Enter => b"\r".to_vec(),
        Key::Backspace => vec![0x7f],
        Key::Tab => {
            if modifiers.shift {
                b"\x1b[Z".to_vec()
            } else {
                b"\t".to_vec()
            }
        }
        Key::Escape => vec![0x1b],
        _ => {
            // Meta (Alt) + printable key -> ESC + char (nano M- combos, etc.)
            if modifiers.alt && !modifiers.ctrl {
                if let Some(c) = meta_char(key) {
                    return Some(vec![0x1b, c]);
                }
            }
            return None;
        }
    };
    if modifiers.alt {
        let mut out = vec![0x1b];
        out.extend_from_slice(&base);
        return Some(out);
    }
    Some(base)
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

fn meta_char(key: Key) -> Option<u8> {
    let c = match key {
        Key::A => 'a',
        Key::B => 'b',
        Key::C => 'c',
        Key::D => 'd',
        Key::E => 'e',
        Key::F => 'f',
        Key::G => 'g',
        Key::H => 'h',
        Key::I => 'i',
        Key::J => 'j',
        Key::K => 'k',
        Key::L => 'l',
        Key::M => 'm',
        Key::N => 'n',
        Key::O => 'o',
        Key::P => 'p',
        Key::Q => 'q',
        Key::R => 'r',
        Key::S => 's',
        Key::T => 't',
        Key::U => 'u',
        Key::V => 'v',
        Key::W => 'w',
        Key::X => 'x',
        Key::Y => 'y',
        Key::Z => 'z',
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
/// Resolve quick tab-switching shortcut (`Cmd+1..9` on macOS, `Alt+1..9` elsewhere).
/// Leaves `Option+1..9` free on macOS so European keyboards can type `|`, `@`, `#`.
pub(super) fn tab_number_shortcut_index(
    key: Key,
    modifiers: egui::Modifiers,
    is_macos: bool,
) -> Option<usize> {
    let valid_mods = if is_macos {
        modifiers.mac_cmd && !modifiers.ctrl && !modifiers.alt && !modifiers.shift
    } else {
        modifiers.alt && !modifiers.ctrl && !modifiers.shift && !modifiers.mac_cmd
    };
    if !valid_mods {
        return None;
    }
    match key {
        Key::Num1 => Some(0),
        Key::Num2 => Some(1),
        Key::Num3 => Some(2),
        Key::Num4 => Some(3),
        Key::Num5 => Some(4),
        Key::Num6 => Some(5),
        Key::Num7 => Some(6),
        Key::Num8 => Some(7),
        Key::Num9 => Some(8),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui;
    #[test]
    fn copy_event_maps_cmd_c_on_macos_and_ctrl_shift_c_elsewhere() {
        // macOS: Cmd+C is always a copy (plain Ctrl+C never becomes Event::Copy).
        assert!(copy_event_is_copy(true, false, false, false, false));
        assert!(copy_event_is_copy(true, false, false, false, true));
        // Linux/Windows Ctrl+Shift+C copies.
        assert!(copy_event_is_copy(false, false, true, true, false));
        assert!(copy_event_is_copy(false, true, true, true, false));
        // Dedicated Copy key (no Ctrl) copies.
        assert!(copy_event_is_copy(false, false, false, false, false));
        // Plain Ctrl+C sends SIGINT, except Windows with an active selection.
        assert!(!copy_event_is_copy(false, false, true, false, false));
        assert!(!copy_event_is_copy(false, false, true, false, true));
        assert!(!copy_event_is_copy(false, true, true, false, false));
        assert!(copy_event_is_copy(false, true, true, false, true));
    }
    #[test]
    fn scroll_delta_accumulates_into_whole_lines() {
        let mut accum = 0.0;
        let px = 20.0;
        // Trackpad-sized deltas must not scroll a full line on every frame.
        for _ in 0..9 {
            assert_eq!(scroll_lines(&mut accum, 2.0, px), 0);
        }
        // 18 points accumulated; the next 2 reach the 20-point line.
        assert_eq!(scroll_lines(&mut accum, 2.0, px), 1);
        // The remainder is kept between calls.
        assert_eq!(scroll_lines(&mut accum, 19.0, px), 0);
        assert_eq!(scroll_lines(&mut accum, 1.0, px), 1);
        // Reversing direction discards the stale remainder.
        assert_eq!(scroll_lines(&mut accum, 10.0, px), 0);
        assert_eq!(scroll_lines(&mut accum, -20.0, px), 1);
    }
    #[test]
    fn option_composed_characters_are_not_meta_forwarded() {
        let alt = egui::Modifiers::ALT;
        let alt_ctrl = egui::Modifiers::ALT | egui::Modifiers::CTRL;
        let alt_cmd = egui::Modifiers::ALT | egui::Modifiers::COMMAND;

        // On macOS, Option+2 types "@" via Event::Text; the Meta sequence
        // must be suppressed or the shell redraws the line and shows "@@".
        assert_eq!(
            option_composes_text(Key::Num2, alt),
            cfg!(target_os = "macos")
        );
        // Ctrl/⌘ combos produce no Text event: keep their key sequences.
        assert!(!option_composes_text(Key::Num2, alt_ctrl));
        assert!(!option_composes_text(Key::Num2, alt_cmd));
        // Special keys keep their Option-modified escape sequences.
        assert!(!option_composes_text(Key::ArrowLeft, alt));
        assert!(!option_composes_text(Key::Enter, alt));
    }
    #[test]
    fn key_forwarding_control_bytes() {
        let none = egui::Modifiers::NONE;
        let ctrl = egui::Modifiers::CTRL;
        let ctrl_shift = egui::Modifiers::CTRL | egui::Modifiers::SHIFT;

        // SIGINT, nano exit (^X), nano page down (^V)
        assert_eq!(key_to_bytes(Key::C, ctrl, false), Some(vec![0x03]));
        assert_eq!(key_to_bytes(Key::X, ctrl, false), Some(vec![0x18]));
        assert_eq!(key_to_bytes(Key::V, ctrl, false), Some(vec![0x16]));
        // Ctrl+Shift+C/V are handled by the app (copy/paste), never forwarded
        assert_eq!(key_to_bytes(Key::C, ctrl_shift, false), None);
        assert_eq!(key_to_bytes(Key::V, ctrl_shift, false), None);
        // enter / backspace
        assert_eq!(key_to_bytes(Key::Enter, none, false), Some(b"\r".to_vec()));
        assert_eq!(key_to_bytes(Key::Backspace, none, false), Some(vec![0x7f]));
    }
    #[test]
    fn key_forwarding_sequences() {
        let none = egui::Modifiers::NONE;
        let ctrl = egui::Modifiers::CTRL;
        let shift = egui::Modifiers::SHIFT;
        let alt = egui::Modifiers::ALT;

        // arrows: plain + application cursor mode
        assert_eq!(
            key_to_bytes(Key::ArrowUp, none, false),
            Some(b"\x1b[A".to_vec())
        );
        assert_eq!(
            key_to_bytes(Key::ArrowUp, none, true),
            Some(b"\x1bOA".to_vec())
        );
        // modifier-parameter sequences (bash word jump, etc.)
        assert_eq!(
            key_to_bytes(Key::ArrowRight, ctrl, false),
            Some(b"\x1b[1;5C".to_vec())
        );
        assert_eq!(
            key_to_bytes(Key::ArrowUp, shift, false),
            Some(b"\x1b[1;2A".to_vec())
        );
        // meta / alt combos (nano M- shortcuts)
        assert_eq!(key_to_bytes(Key::B, alt, false), Some(b"\x1bb".to_vec()));
        assert_eq!(
            key_to_bytes(Key::ArrowLeft, alt, false),
            Some(b"\x1b[1;3D".to_vec())
        );
        // F-keys reach full-screen apps (nano save, mc menus)
        assert_eq!(key_to_bytes(Key::F2, none, false), Some(b"\x1bOQ".to_vec()));
        assert_eq!(
            key_to_bytes(Key::F10, none, false),
            Some(b"\x1b[21~".to_vec())
        );
    }
    #[test]
    fn tab_number_shortcut_respects_platform_and_modifiers() {
        let opt = egui::Modifiers {
            alt: true,
            ..egui::Modifiers::NONE
        };
        let cmd = egui::Modifiers {
            mac_cmd: true,
            command: true,
            ..egui::Modifiers::NONE
        };
        let altgr = egui::Modifiers {
            ctrl: true,
            alt: true,
            ..egui::Modifiers::NONE
        };
        // On macOS, Option+1/2/3 must pass through for |, @, # while Cmd+1/2/3 switches tabs.
        assert_eq!(tab_number_shortcut_index(Key::Num1, opt, true), None);
        assert_eq!(tab_number_shortcut_index(Key::Num2, opt, true), None);
        assert_eq!(tab_number_shortcut_index(Key::Num1, cmd, true), Some(0));
        assert_eq!(tab_number_shortcut_index(Key::Num3, cmd, true), Some(2));

        // On Linux/Windows, Alt+1..9 switches tabs, while AltGr (Ctrl+Alt) or Shift does not.
        assert_eq!(tab_number_shortcut_index(Key::Num2, opt, false), Some(1));
        assert_eq!(tab_number_shortcut_index(Key::Num2, altgr, false), None);
        assert_eq!(
            tab_number_shortcut_index(
                Key::Num2,
                egui::Modifiers {
                    alt: true,
                    shift: true,
                    ..egui::Modifiers::NONE
                },
                false
            ),
            None
        );
    }
}
