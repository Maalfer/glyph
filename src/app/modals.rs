//! Modal dialogs: the tab editor (name + color) and the split menu.

use super::settings::styled_text_edit;
use super::style::{blend_color, parse_hex_color, to_color32};
use super::tabbar::TAB_COLORS;
use crate::icons::{self, Icon};
use eframe::egui::{self, Color32, Key, RichText, Stroke};

use super::GlyphApp;

impl GlyphApp {
    pub(super) fn render_modals(&mut self, ctx: &egui::Context) {
        self.render_settings_modal(ctx);
        self.render_tab_modals(ctx);
        self.render_split_modal(ctx);
    }

    pub(super) fn modal_close_button(ui: &mut egui::Ui, color: Color32) -> bool {
        let (rect, resp) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::click());
        if resp.hovered() {
            ui.painter()
                .rect_filled(rect, 5.0, Color32::from_white_alpha(18));
        }
        icons::paint(&ui.painter(), Icon::Close, rect.shrink(5.0), color);
        resp.on_hover_text("Cerrar (Esc)").clicked()
    }

    pub(super) fn render_tab_modals(&mut self, ctx: &egui::Context) {
        let border = blend_color(to_color32(self.theme.fg), to_color32(self.theme.bg), 0.82);
        let text = to_color32(self.theme.fg);
        let muted = blend_color(to_color32(self.theme.fg), to_color32(self.theme.bg), 0.45);

        let frame = egui::Frame::popup(&ctx.style())
            .fill(to_color32(self.theme.bg))
            .stroke(Stroke::new(1.0_f32, border))
            .inner_margin(egui::Margin::same(14));

        if self.rename_open {
            let mut name_text = self.rename_text.clone();
            let mut pending_color = self.pending_tab_color;
            let mut custom = self.custom_color.clone();
            let select_all = self.rename_select_all;
            let mut select_applied = false;
            let mut pending_changed = false;
            let mut action: Option<bool> = None; // Some(true)=aplicar, Some(false)=cancelar
            let mut header_close = false;
            let resp = egui::Modal::new(egui::Id::new("glyph_rename_modal"))
                .frame(frame)
                .backdrop_color(Color32::from_black_alpha(140))
                .show(ctx, |ui| {
                    ui.set_min_width(320.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Renombrar pestaña")
                                .color(text)
                                .strong()
                                .size(14.0),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            header_close = Self::modal_close_button(ui, muted);
                        });
                    });
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("Nombre visible para esta pestaña")
                            .color(muted)
                            .size(12.0),
                    );
                    let edit = styled_text_edit(
                        ui,
                        &mut name_text,
                        "Ej: frontend, logs, ssh",
                        290.0,
                        blend_color(text, to_color32(self.theme.bg), 0.7),
                    );
                    if select_all {
                        // egui 0.31: the TextEdit state is stored per widget
                        // id (`TextEditOutput.state`, persisted via
                        // `TextEditState::load`/`store`). Select the whole
                        // current name exactly once, so typing replaces it
                        // without a prior double-click or Ctrl+A. CCursor
                        // indices are character counts, not bytes.
                        let len_chars = name_text.chars().count();
                        let mut state = egui::widgets::text_edit::TextEditState::load(
                            ui.ctx(),
                            edit.id,
                        )
                        .unwrap_or_default();
                        state.cursor.set_char_range(Some(egui::text::CCursorRange::two(
                            egui::text::CCursor::new(0),
                            egui::text::CCursor::new(len_chars),
                        )));
                        state.store(ui.ctx(), edit.id);
                        select_applied = true;
                        ui.ctx().request_repaint();
                    }
                    if !ui.memory(|m| m.has_focus(edit.id)) {
                        edit.request_focus();
                    }
                    let enter_pressed = ui.input(|i| i.key_pressed(Key::Enter));
                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("Color de pestaña")
                            .color(text)
                            .strong()
                            .size(13.0),
                    );
                    ui.label(
                        RichText::new("Elige un color para esta pestaña")
                            .color(muted)
                            .size(12.0),
                    );
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        for c in TAB_COLORS {
                            let selected = pending_color == Some(c);
                            let (rect, swatch) = ui
                                .allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::click());
                            ui.painter().rect_filled(rect, 6.0, c);
                            if selected {
                                ui.painter().rect_stroke(
                                    rect,
                                    6.0,
                                    Stroke::new(2.0_f32, text),
                                    egui::StrokeKind::Inside,
                                );
                            }
                            if swatch.clicked() {
                                pending_color = Some(c);
                                pending_changed = true;
                                // Apply immediately (as the old standalone
                                // color modal did) so the choice survives
                                // closing the dialog by any means; Guardar
                                // writes the same pending value again.
                                self.tabs[self.active].color = Some(c);
                            }
                        }
                    });
                    ui.add_space(8.0);
                    let mut custom_has_focus = false;
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Custom #RRGGBB").color(muted));
                        let custom_edit = styled_text_edit(
                            ui,
                            &mut custom,
                            "#7c6dff",
                            120.0,
                            blend_color(text, to_color32(self.theme.bg), 0.7),
                        );
                        custom_has_focus = custom_edit.has_focus();
                        if ui.button("Aplicar").clicked()
                            || (enter_pressed && custom_edit.has_focus())
                        {
                            if let Some(c) = parse_hex_color(&custom) {
                                pending_color = Some(c);
                                pending_changed = true;
                                self.tabs[self.active].color = Some(c);
                            } else {
                                self.set_status("Color inválido, usa #RRGGBB".to_string());
                            }
                        }
                    });
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("Quitar color").clicked() {
                            pending_color = None;
                            pending_changed = true;
                            self.tabs[self.active].color = None;
                        }
                        if pending_color.is_none() {
                            ui.label(RichText::new("Sin color").color(muted).size(12.0));
                        }
                    });
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        // Enter saves from anywhere except the custom
                        // color field (where it means "apply this hex").
                        // The name field check alone missed saves after
                        // clicking a swatch, which moves focus off it.
                        if ui.button("Guardar").clicked()
                            || (enter_pressed && !custom_has_focus)
                        {
                            action = Some(true);
                        }
                        if ui.button("Usar ruta").clicked() {
                            action = Some(false);
                            self.tabs[self.active].custom_title = None;
                            self.refresh_tab_titles();
                            self.set_status("Nombre restablecido a la ruta actual".to_string());
                        }
                        if ui.button("Cancelar").clicked() {
                            action = Some(false);
                        }
                    });
                });
            if resp.backdrop_response.clicked() {
                action = Some(false);
            }
            if header_close {
                action = Some(false);
            }
            if let Some(apply) = action {
                if apply {
                    let t = name_text.trim().to_string();
                    if !t.is_empty() {
                        self.tabs[self.active].custom_title = Some(t);
                        self.set_status("Pestaña renombrada".to_string());
                    } else {
                        self.tabs[self.active].custom_title = None;
                        self.refresh_tab_titles();
                        self.set_status("Nombre restablecido a la ruta actual".to_string());
                    }
                    self.tabs[self.active].color = pending_color;
                }
                // Cancelar/cerrar/fondo and "Usar ruta" (whose name reset
                // already happened inside the closure) discard only the
                // name edit: color picks were already applied when made.
                self.rename_open = false;
                // The tab bar was already painted this frame (before the
                // modals), and this app schedules no idle frames: without
                // an explicit repaint the new name/color would not show
                // until the next input/PTY event, looking unapplied.
                ctx.request_repaint();
            } else {
                self.rename_text = name_text;
                self.custom_color = custom;
                self.pending_tab_color = pending_color;
            }
            if select_applied {
                self.rename_select_all = false;
            }
            if pending_changed && self.rename_open {
                ctx.request_repaint();
            }
        }
    }

    pub(super) fn render_split_modal(&mut self, ctx: &egui::Context) {
        if !self.split_open {
            return;
        }
        let border = blend_color(to_color32(self.theme.fg), to_color32(self.theme.bg), 0.82);
        let text = to_color32(self.theme.fg);
        let muted = blend_color(to_color32(self.theme.fg), to_color32(self.theme.bg), 0.45);
        let accent = to_color32(self.theme.accent);
        let frame = egui::Frame::popup(&ctx.style())
            .fill(to_color32(self.theme.bg))
            .stroke(Stroke::new(1.0_f32, border))
            .inner_margin(egui::Margin::same(14));
        let mut close = false;
        let mut choice: Option<bool> = None; // Some(true)=columnas, Some(false)=filas
        let mut header_close = false;
        let resp = egui::Modal::new(egui::Id::new("glyph_split_modal"))
            .frame(frame)
            .backdrop_color(Color32::from_black_alpha(140))
            .show(ctx, |ui| {
                ui.set_min_width(340.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Dividir panel")
                            .color(text)
                            .strong()
                            .size(14.0),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        header_close = Self::modal_close_button(ui, muted);
                    });
                });
                ui.add_space(6.0);
                ui.label(
                    RichText::new("El panel activo se dividirá en dos con su propia shell.")
                        .color(muted)
                        .size(12.0),
                );
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    let big = egui::Button::new(
                        RichText::new("▢  Lado a lado").color(text).size(13.0),
                    );
                    if ui
                        .add(big)
                        .on_hover_text("Divisor vertical: dos paneles en columnas")
                        .clicked()
                    {
                        choice = Some(true);
                    }
                    let big2 = egui::Button::new(
                        RichText::new("▤  Arriba y abajo").color(text).size(13.0),
                    );
                    if ui
                        .add(big2)
                        .on_hover_text("Divisor horizontal: dos paneles apilados")
                        .clicked()
                    {
                        choice = Some(false);
                    }
                });
                ui.add_space(6.0);
                ui.label(
                    RichText::new("Arrastra el divisor para cambiar el tamaño cuando quieras.")
                        .color(accent.gamma_multiply(0.9))
                        .size(11.5),
                );
            });
        if resp.backdrop_response.clicked() {
            close = true;
        }
        if header_close {
            close = true;
        }
        if let Some(vertical) = choice {
            self.split_active_pane(vertical);
            self.split_open = false;
        } else if close {
            self.split_open = false;
        }
    }

}
