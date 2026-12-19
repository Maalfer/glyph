//! Color utilities, contrast math and egui style setup.

use crate::terminal::Theme;
use eframe::egui::{self, Color32};

pub(super) const TEXT: Color32 = Color32::from_rgb(0xe6, 0xe8, 0xeb);
pub(super) const SUGGESTION: Color32 = Color32::from_rgb(0x5d, 0x64, 0x75);
pub(super) fn parse_hex_color(s: &str) -> Option<Color32> {
    let t = s.trim().trim_start_matches('#');
    if t.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&t[0..2], 16).ok()?;
    let g = u8::from_str_radix(&t[2..4], 16).ok()?;
    let b = u8::from_str_radix(&t[4..6], 16).ok()?;
    Some(Color32::from_rgb(r, g, b))
}
pub(super) fn to_color32(c: crate::terminal::Color) -> Color32 {
    Color32::from_rgb(c.r, c.g, c.b)
}
pub(super) fn setup_style(ctx: &egui::Context, theme: &Theme) {
    ctx.options_mut(|o| {
        o.zoom_with_keyboard = false;
        // egui's default 0.3 s double-click window is shorter than a
        // typical human double-click (~0.35-0.5 s), which made tab
        // double-clicks (rename) and word selection feel flaky. 0.5 s
        // matches common OS defaults.
        o.input_options.max_double_click_delay = 0.5;
    });
    let mut style = (*ctx.style()).clone();
    // Detect light themes by their panel luminance, not by name, so themes
    // like Solarized Light also get light menus, tooltips and hovers.
    let is_light = is_light_theme(to_color32(theme.panel));
    style.visuals = if is_light {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    style.visuals.panel_fill = to_color32(theme.panel);
    style.visuals.window_fill = to_color32(theme.bg);
    style.visuals.extreme_bg_color = to_color32(theme.panel);
    style.visuals.widgets.noninteractive.fg_stroke.color = to_color32(theme.fg);
    style.visuals.widgets.inactive.fg_stroke.color = to_color32(theme.fg);
    style.visuals.override_text_color = Some(to_color32(theme.fg));
    ctx.set_style(style);
}
pub(super) fn blend_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

fn relative_luminance(c: Color32) -> f32 {
    let channel = |v: u8| {
        let v = v as f32 / 255.0;
        if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
}

pub(super) fn contrast_ratio(a: Color32, b: Color32) -> f32 {
    let (light, dark) = {
        let (la, lb) = (relative_luminance(a), relative_luminance(b));
        if la >= lb { (la, lb) } else { (lb, la) }
    };
    (light + 0.05) / (dark + 0.05)
}

/// Nudge `fg` toward white (dark backgrounds) or black (light backgrounds)
/// until it clears a readable contrast against `bg`. Keeps icon strokes such
/// as the window controls visible on every theme.
pub(super) fn ensure_contrast(fg: Color32, bg: Color32, min_ratio: f32) -> Color32 {
    if contrast_ratio(fg, bg) >= min_ratio {
        return fg;
    }
    let target = if contrast_ratio(Color32::WHITE, bg) >= contrast_ratio(Color32::BLACK, bg) {
        Color32::WHITE
    } else {
        Color32::BLACK
    };
    let mut color = fg;
    for step in 1..=10 {
        color = blend_color(fg, target, step as f32 * 0.1);
        if contrast_ratio(color, bg) >= min_ratio {
            break;
        }
    }
    color
}
/// Translucent hover fill that works on both dark and light bars.
pub(super) fn hover_overlay(bg: Color32, alpha: u8) -> Color32 {
    if relative_luminance(bg) < 0.5 {
        Color32::from_white_alpha(alpha)
    } else {
        Color32::from_black_alpha(alpha)
    }
}

pub(super) fn is_light_theme(panel: Color32) -> bool {
    relative_luminance(panel) >= 0.5
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse_hex_color_valid_and_invalid() {
        assert_eq!(parse_hex_color("#ff00aa"), Some(Color32::from_rgb(255, 0, 170)));
        assert_eq!(parse_hex_color("00ff00"), Some(Color32::from_rgb(0, 255, 0)));
        assert_eq!(parse_hex_color("#gg0000"), None);
        assert_eq!(parse_hex_color("#123"), None);
    }
}
