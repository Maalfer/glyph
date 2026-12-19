//! Tab bar chrome: geometry, per-tab visuals and window control buttons.

use super::style::{blend_color, ensure_contrast, hover_overlay, is_light_theme};
use eframe::egui::Color32;
#[cfg(not(target_os = "macos"))]
use eframe::egui::{self, Stroke};

/// Height of the custom tab/window bar. Kept compact to match the macOS
/// title bar feel across all platforms.
pub(super) const TAB_BAR_HEIGHT: f32 = 38.0;
/// Horizontal space reserved on macOS for the native close/minimize/zoom
/// buttons, which AppKit draws over our content view.
#[cfg(target_os = "macos")]
pub(super) const TRAFFIC_LIGHTS_INSET: f32 = 78.0;
pub(super) const TAB_COLORS: [Color32; 8] = [
    Color32::from_rgb(0x7c, 0x6d, 0xff),
    Color32::from_rgb(0x4c, 0xc9, 0xf0),
    Color32::from_rgb(0x54, 0xd1, 0x8f),
    Color32::from_rgb(0xf0, 0xb4, 0x29),
    Color32::from_rgb(0xff, 0x6b, 0x6b),
    Color32::from_rgb(0xff, 0x7a, 0xb8),
    Color32::from_rgb(0x8a, 0x93, 0x9e),
    Color32::from_rgb(0x2d, 0xd4, 0xbf),
];
#[cfg(not(target_os = "macos"))]
#[derive(Clone, Copy)]
pub(super) enum WindowControl {
    Minimize,
    Maximize,
    Close,
}

#[cfg(not(target_os = "macos"))]
pub(super) fn window_control_button(
    ui: &mut egui::Ui,
    size: egui::Vec2,
    kind: WindowControl,
    panel: Color32,
    fg: Color32,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::CLICK);
    let hovered = resp.hovered();
    let bg = match (kind, hovered) {
        (WindowControl::Close, true) => Color32::from_rgb(0xE8, 0x4B, 0x4B),
        (_, true) => hover_overlay(panel, 24),
        _ => Color32::TRANSPARENT,
    };
    let icon = match (kind, hovered) {
        (WindowControl::Close, true) => Color32::WHITE,
        _ => ensure_contrast(fg, panel, 4.5),
    };

    ui.painter().rect_filled(rect, 0.0, bg);

    let c = rect.center();
    let stroke = Stroke::new(1.2_f32, icon);
    match kind {
        WindowControl::Minimize => {
            ui.painter().line_segment(
                [
                    egui::pos2(c.x - 5.0, c.y + 0.5),
                    egui::pos2(c.x + 5.0, c.y + 0.5),
                ],
                stroke,
            );
        }
        WindowControl::Maximize => {
            let r = egui::Rect::from_center_size(c, egui::vec2(10.0, 10.0));
            ui.painter()
                .rect_stroke(r, 2.0, stroke, egui::StrokeKind::Inside);
        }
        WindowControl::Close => {
            ui.painter().line_segment(
                [
                    egui::pos2(c.x - 4.5, c.y - 4.5),
                    egui::pos2(c.x + 4.5, c.y + 4.5),
                ],
                stroke,
            );
            ui.painter().line_segment(
                [
                    egui::pos2(c.x + 4.5, c.y - 4.5),
                    egui::pos2(c.x - 4.5, c.y + 4.5),
                ],
                stroke,
            );
        }
    }

    resp.on_hover_text(crate::i18n::tr(match kind {
        WindowControl::Minimize => crate::i18n::Msg::WindowMinimize,
        WindowControl::Maximize => crate::i18n::Msg::WindowMaximizeRestore,
        WindowControl::Close => crate::i18n::Msg::WindowClose,
    }))
}
#[derive(Debug, Clone, Copy)]
pub(super) struct TabVisuals {
    /// Fill color painted over the tab rectangle (may be `TRANSPARENT` when inactive and uncolored).
    pub(super) bg: Color32,
    /// Actual opaque background behind the tab (equals `panel` when `bg` is `TRANSPARENT`).
    #[cfg_attr(not(test), allow(dead_code))]
    pub(super) effective_bg: Color32,
    /// Text and close-icon color with readable contrast against `effective_bg`.
    pub(super) text: Color32,
    /// Top highlight bar shown on the active tab (both uncolored and colored).
    pub(super) top_accent: Option<Color32>,
    /// Subtle left/right border framing the active tab.
    pub(super) side_border: Option<Color32>,
}

/// Compute high-contrast, theme-aware visuals for a single tab so the active tab
/// stands out clearly from inactive tabs across both dark and light themes.
pub(super) fn compute_tab_visuals(
    active: bool,
    hovered: bool,
    custom_color: Option<Color32>,
    panel: Color32,
    term_bg: Color32,
    fg: Color32,
    accent: Color32,
) -> TabVisuals {
    let light = is_light_theme(panel);
    if active {
        let base_accent = custom_color.unwrap_or(accent);
        let bg = match custom_color {
            Some(c) => {
                let anchor = if light { Color32::WHITE } else { term_bg };
                blend_color(c, anchor, 0.45)
            }
            None if light => blend_color(blend_color(term_bg, Color32::WHITE, 0.65), accent, 0.06),
            None => blend_color(blend_color(panel, fg, 0.14), accent, 0.09),
        };
        let text = ensure_contrast(fg, bg, 5.5);
        let top_accent = Some(ensure_contrast(base_accent, bg, 2.4));
        let side_border = Some(blend_color(base_accent, bg, 0.45));
        TabVisuals {
            bg,
            effective_bg: bg,
            text,
            top_accent,
            side_border,
        }
    } else {
        let (bg, effective_bg) = match custom_color {
            Some(c) => {
                let tinted = blend_color(c, panel, if hovered { 0.80 } else { 0.91 });
                (tinted, tinted)
            }
            None if hovered => {
                let overlay = hover_overlay(panel, 16);
                let target = if light { Color32::BLACK } else { Color32::WHITE };
                let eff = blend_color(panel, target, 16.0 / 255.0);
                (overlay, eff)
            }
            None => (Color32::TRANSPARENT, panel),
        };
        let text = if hovered {
            ensure_contrast(blend_color(fg, effective_bg, 0.25), effective_bg, 4.5)
        } else {
            ensure_contrast(blend_color(fg, effective_bg, 0.64), effective_bg, 3.0)
        };
        TabVisuals {
            bg,
            effective_bg,
            text,
            top_accent: None,
            side_border: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::app::style::{contrast_ratio, to_color32};
    use super::*;
    #[test]
    fn active_tab_visuals_meet_contrast_and_separation_across_themes() {
        for theme in crate::terminal::Theme::presets() {
            let panel = to_color32(theme.panel);
            let term_bg = to_color32(theme.bg);
            let fg = to_color32(theme.fg);
            let accent = to_color32(theme.accent);

            let active = compute_tab_visuals(true, false, None, panel, term_bg, fg, accent);
            let inactive = compute_tab_visuals(false, false, None, panel, term_bg, fg, accent);

            assert!(
                active.top_accent.is_some(),
                "{}: active uncolored tab should display top accent bar",
                theme.name
            );
            assert!(
                active.side_border.is_some(),
                "{}: active uncolored tab should display side borders",
                theme.name
            );
            assert!(inactive.top_accent.is_none());
            assert!(inactive.side_border.is_none());

            let active_cr = contrast_ratio(active.text, active.effective_bg);
            let inactive_cr = contrast_ratio(inactive.text, inactive.effective_bg);
            assert!(
                active_cr >= 4.5,
                "{}: active tab text contrast too low ({active_cr:.2})",
                theme.name
            );
            assert!(
                inactive_cr >= 3.0,
                "{}: inactive tab text contrast too low ({inactive_cr:.2})",
                theme.name
            );
            assert!(
                active_cr > inactive_cr,
                "{}: active tab text ({active_cr:.2}) should contrast more than inactive ({inactive_cr:.2})",
                theme.name
            );
            assert_ne!(
                active.effective_bg, inactive.effective_bg,
                "{}: active and inactive backgrounds must differ",
                theme.name
            );

            for color in TAB_COLORS {
                let colored_active =
                    compute_tab_visuals(true, false, Some(color), panel, term_bg, fg, accent);
                let colored_inactive =
                    compute_tab_visuals(false, false, Some(color), panel, term_bg, fg, accent);
                let colored_active_cr =
                    contrast_ratio(colored_active.text, colored_active.effective_bg);
                let colored_inactive_cr =
                    contrast_ratio(colored_inactive.text, colored_inactive.effective_bg);
                assert!(
                    colored_active_cr >= 4.5,
                    "{} ({color:?}): active colored tab contrast too low ({colored_active_cr:.2})",
                    theme.name
                );
                assert!(
                    colored_inactive_cr >= 3.0,
                    "{} ({color:?}): inactive colored tab contrast too low ({colored_inactive_cr:.2})",
                    theme.name
                );
                assert!(colored_active.top_accent.is_some());
            }
        }
    }
}
