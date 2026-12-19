//! Encoding de eventos de ratón de egui a bytes del protocolo de ratón
//! del terminal (X10 / normal / button / any-event × SGR, URxvt, UTF8).

use crate::terminal::{MouseEncoding, MouseMode};
use eframe::egui::Modifiers;

// One parameter per field of the terminal mouse-report protocol: grouping
// them into a struct would only shift the verbosity to every call site.
#[allow(clippy::too_many_arguments)]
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

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::Modifiers;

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
}
