//! Settings dialog building blocks: layout constants, palette, sidebar and
//! section widgets.

/// Categories of the settings dialog (sidebar order = display order).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum SettingsTab {
    Temas,
    Apariencia,
    Configuracion,
    Atajos,
    Ayuda,
}


use super::shell_integration::PromptColors;
use super::style::{blend_color, to_color32};
use crate::i18n::{tr, Msg};
use crate::icons::{self, Icon};
use crate::terminal::Theme;
use eframe::egui::{self, Color32, FontId, RichText, TextEdit};

/// Settings dialog layout: a fixed-size modal with the category sidebar on
/// the left and the selected page on the right. Keeping the dialog size
/// constant means new settings never stretch it; the pages scroll instead.
pub(super) const SETTINGS_MODAL_SIZE: egui::Vec2 = egui::Vec2::new(780.0, 540.0);
/// Lower bound for the dialog when the window is too small for the full size.
pub(super) const SETTINGS_MODAL_MIN_SIZE: egui::Vec2 = egui::Vec2::new(420.0, 340.0);
/// Sidebar column width inside the settings dialog.
pub(super) const SETTINGS_SIDEBAR_WIDTH: f32 = 172.0;
/// Vertical space taken by the dialog title row (incl. the spacing below it).
pub(super) const SETTINGS_HEADER_RESERVE: f32 = 30.0;
/// Vertical space taken by the dialog footer (spacing + separator + row).
pub(super) const SETTINGS_FOOTER_RESERVE: f32 = 42.0;
/// Sidebar entries of the settings dialog, in display order. Adding a new
/// category only needs a new `SettingsTab` variant and one entry here.
pub(super) const SETTINGS_CATEGORIES: [(SettingsTab, Icon); 5] = [
    (SettingsTab::Temas, Icon::Palette),
    (SettingsTab::Apariencia, Icon::Sliders),
    (SettingsTab::Configuracion, Icon::Gear),
    (SettingsTab::Atajos, Icon::Keyboard),
    (SettingsTab::Ayuda, Icon::Help),
];

/// Sidebar label of a settings category (localized).
pub(super) fn settings_tab_label(tab: SettingsTab) -> &'static str {
    tr(match tab {
        SettingsTab::Temas => Msg::NavThemes,
        SettingsTab::Apariencia => Msg::NavAppearance,
        SettingsTab::Configuracion => Msg::NavGeneral,
        SettingsTab::Atajos => Msg::NavShortcuts,
        SettingsTab::Ayuda => Msg::NavHelp,
    })
}
/// Live preview of a prompt style, drawn with the active theme colors.
pub(super) fn render_prompt_preview(ui: &mut egui::Ui, style: &str, c: &PromptColors) {
    let mono = |text: &str, color: Color32| RichText::new(text.to_string()).color(color).monospace();
    let muted = |text: &str| mono(text, c.muted);

    match style {
        "minimal" => {
            ui.horizontal(|ui| {
                ui.label(mono("~/proyecto", c.dir));
                ui.label(mono("  ", c.muted));
                ui.label(mono("❯", c.ok));
            });
        }
        "flecha" => {
            ui.horizontal(|ui| {
                ui.label(mono("➜  ", c.ok));
                ui.label(mono("~/proyecto", c.dir));
                ui.label(muted(" git:("));
                ui.label(mono("main", c.branch));
                ui.label(muted(")"));
            });
        }
        "pro" => {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(muted("╭─  "));
                    ui.label(mono("mario@macbook", c.user));
                    ui.label(muted("  in  "));
                    ui.label(mono("~/proyecto", c.dir));
                    ui.label(muted("  on  "));
                    ui.label(mono("main", c.branch));
                });
                ui.horizontal(|ui| {
                    ui.label(mono("╰─", c.ok));
                    ui.label(mono(" ❯ ", c.muted));
                });
            });
        }
        "bloque" => {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(muted("┌─["));
                    ui.label(mono("mario@macbook", c.user));
                    ui.label(muted("]─["));
                    ui.label(mono("~/proyecto", c.dir));
                    ui.label(muted("]─["));
                    ui.label(mono("main", c.branch));
                    ui.label(muted("]"));
                });
                ui.horizontal(|ui| {
                    ui.label(muted("└─["));
                    ui.label(mono("❯", c.ok));
                    ui.label(muted("]"));
                });
            });
        }
        _ => {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(muted("╭─  "));
                    ui.label(mono("mario@macbook", c.user));
                    ui.label(muted("  "));
                    ui.label(mono("~/proyecto", c.dir));
                    ui.label(muted(" git:("));
                    ui.label(mono("main", c.branch));
                    ui.label(muted(")"));
                });
                ui.horizontal(|ui| {
                    ui.label(mono("╰─", c.ok));
                    ui.label(mono(" ❯ ", c.muted));
                });
            });
        }
    }
}

/// TextEdit with a subtle placeholder drawn in a very muted gray.
pub(super) fn styled_text_edit(
    ui: &mut egui::Ui,
    text: &mut String,
    hint: &str,
    width: f32,
    hint_color: Color32,
) -> egui::Response {
    let response = ui.add(TextEdit::singleline(text).desired_width(width));
    if text.is_empty() && !response.has_focus() {
        let pos = egui::pos2(response.rect.left() + 8.0, response.rect.center().y);
        // Clip the hint to the field so long hints never paint over the
        // widgets that follow (e.g. the Aplicar button).
        let painter = ui
            .painter()
            .with_clip_rect(response.rect.intersect(ui.clip_rect()));
        painter.text(pos, egui::Align2::LEFT_CENTER, hint, FontId::proportional(13.0), hint_color);
    }
    response
}

/// Palette used by the settings dialog, derived from the active theme so it
/// follows light and dark themes alike.
pub(super) struct SettingsColors {
    pub(super) bg: Color32,
    pub(super) panel: Color32,
    pub(super) border: Color32,
    pub(super) text: Color32,
    pub(super) muted: Color32,
    pub(super) accent: Color32,
}

impl SettingsColors {
    pub(super) fn from_theme(theme: &Theme) -> Self {
        Self {
            bg: to_color32(theme.bg),
            panel: to_color32(theme.panel),
            border: blend_color(to_color32(theme.fg), to_color32(theme.bg), 0.82),
            text: to_color32(theme.fg),
            muted: blend_color(to_color32(theme.fg), to_color32(theme.bg), 0.45),
            accent: to_color32(theme.accent),
        }
    }
}

/// Sidebar entry of the settings dialog: full-width row with icon + label.
/// The selected entry gets a subtle accent tint and a left accent bar, as in
/// modern settings UIs (macOS System Settings, VS Code).
pub(super) fn settings_nav_item(
    ui: &mut egui::Ui,
    icon: Icon,
    label: &str,
    selected: bool,
    current: &mut SettingsTab,
    value: SettingsTab,
    c: &SettingsColors,
) {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 30.0), egui::Sense::click());

    if selected {
        let bg = blend_color(c.accent, c.bg, 0.88);
        ui.painter().rect_filled(rect, 6.0, bg);
        let bar = egui::Rect::from_min_size(
            egui::pos2(rect.left() + 1.0, rect.center().y - 9.0),
            egui::vec2(3.0, 18.0),
        );
        ui.painter().rect_filled(bar, 1.5, c.accent);
    } else if response.hovered() {
        let bg = blend_color(c.text, c.bg, 0.94);
        ui.painter().rect_filled(rect, 6.0, bg);
    }

    let icon_rect = egui::Rect::from_center_size(
        egui::pos2(rect.left() + 16.0, rect.center().y),
        egui::vec2(14.0, 14.0),
    );
    icons::paint(
        ui.painter(),
        icon,
        icon_rect,
        if selected { c.accent } else { c.muted },
    );

    let font_id = FontId::proportional(13.0);
    let label_color = if selected {
        c.text
    } else {
        blend_color(c.text, c.bg, 0.3)
    };
    let galley = ui.painter().layout_no_wrap(label.to_string(), font_id, label_color);
    let text_pos = egui::pos2(rect.left() + 28.0, rect.center().y - galley.size().y * 0.5);
    ui.painter().galley(text_pos, galley, label_color);

    if response.clicked() {
        *current = value;
    }
}

/// Titled group used by every block of a settings page. Centralizes the look
/// so adding a new setting is just one more section call.
pub(super) fn settings_section(
    ui: &mut egui::Ui,
    title: &str,
    c: &SettingsColors,
    body: impl FnOnce(&mut egui::Ui),
) {
    ui.group(|ui| {
        // Every section spans the full page width, no matter how narrow its
        // content is, so all groups line up visually.
        ui.set_min_width(ui.available_width().max(0.0));
        ui.label(RichText::new(title).color(c.text).strong().size(13.0));
        ui.add_space(4.0);
        body(ui);
    });
}
