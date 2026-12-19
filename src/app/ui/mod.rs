//! Frame rendering: the terminal area (split-pane layout, drag & drop
//! overlay, per-frame cell metrics). The custom tab bar lives in `tab_bar`
//! and each pane's grid in `pane`.

mod pane;
mod tab_bar;

use crate::app::panes::layout_interact;
use crate::i18n::{tr, tr_with, Msg};
use crate::app::style::{blend_color, to_color32};
use crate::app::GlyphApp;
use eframe::egui::{self, Color32, FontId, Stroke};

impl GlyphApp {
    pub(in crate::app) fn render_terminal(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(to_color32(self.theme.bg))
                    .inner_margin(egui::Margin::same(10)),
            )
            .show(ctx, |ui| {
                self.measure_cell(ui);

                let ctrl = ui.input(|i| i.modifiers.ctrl);
                let scroll_delta = ui.input(|i| i.raw_scroll_delta.y);
                if ctrl && scroll_delta != 0.0 {
                    // Ctrl+scroll: zoom de fuente solo en la terminal
                    let factor = if scroll_delta > 0.0 { 1.12 } else { 1.0 / 1.12 };
                    self.font_size = (self.font_size * factor).clamp(8.0, 32.0);
                    self.save_settings();
                    ui.ctx().request_repaint();
                }

                let (response, painter) = ui.allocate_painter(
                    ui.available_size(),
                    egui::Sense::CLICK | egui::Sense::DRAG,
                );
                let area = response.rect;
                let bg = to_color32(self.theme.bg);
                painter.rect_filled(area, 0.0, bg);

                let border_dim =
                    blend_color(to_color32(self.theme.fg), to_color32(self.theme.bg), 0.92);
                let border = blend_color(to_color32(self.theme.fg), to_color32(self.theme.bg), 0.82);
                let accent = to_color32(self.theme.accent);

                // 1) Layout del árbol de paneles + divisores arrastrables
                let mut pane_rects: Vec<(usize, egui::Rect)> = Vec::new();
                {
                    let tab = &mut self.tabs[self.active];
                    layout_interact(
                        ui,
                        &painter,
                        &mut tab.root,
                        area,
                        self.active,
                        0,
                        &mut pane_rects,
                        accent,
                        border,
                        border_dim,
                    );
                }
                // Fresh rects for the file-drop handler of the next frame
                // (drops must reach the pane under the cursor). Assigned
                // after the render loop below to avoid cloning per frame.
                self.pane_rects_tab = Some(self.active);

                // 2) Render de cada panel
                let mut focus_req: Option<usize> = None;
                let mut copy_text: Option<String> = None;
                let mut close_pane: Option<usize> = None;
                let mut statuses: Vec<String> = Vec::new();
                for (pane_id, rect) in &pane_rects {
                    let out = self.render_pane(
                        ui,
                        &painter,
                        *pane_id,
                        *rect,
                        self.active,
                        ctrl,
                        scroll_delta,
                    );
                    if out.focus {
                        focus_req = Some(*pane_id);
                    }
                    if let Some(t) = out.copy_text {
                        copy_text = Some(t);
                    }
                    if out.close {
                        close_pane = Some(*pane_id);
                    }
                    if let Some(st) = out.status {
                        statuses.push(st);
                    }
                }
                self.pane_rects = pane_rects;

                // 3) Drag & drop de archivos: overlay de feedback mientras un
                // archivo (o varios) del sistema operativo sobrevuela la
                // terminal; la inserción real la hace handle_file_drop.
                let overlays_open =
                    self.show_settings || self.rename_open || self.split_open;
                // Gate on emptiness first: the common frame has no hovered
                // files and must not clone the Vec at all.
                let has_hovered_files = ui.input(|i| !i.raw.hovered_files.is_empty());
                if has_hovered_files && !overlays_open {
                    let hovered_files = ui.input(|i| i.raw.hovered_files.clone());
                    let count = hovered_files.len();
                    let tint = Color32::from_rgba_unmultiplied(
                        accent.r(),
                        accent.g(),
                        accent.b(),
                        26,
                    );
                    painter.rect_filled(area, 12.0, tint);
                    painter.rect_stroke(
                        area.shrink(6.0),
                        12.0,
                        Stroke::new(1.6, accent),
                        egui::StrokeKind::Inside,
                    );
                    let hint = if count > 1 {
                        tr_with(Msg::DropHintPlural, &[&count.to_string()])
                    } else {
                        tr(Msg::DropHintOne).to_string()
                    };
                    painter.text(
                        area.center(),
                        egui::Align2::CENTER_CENTER,
                        &hint,
                        FontId::proportional(self.font_size + 4.0),
                        to_color32(self.theme.fg),
                    );
                }

                if let Some(id) = focus_req {
                    let changed = self.tabs[self.active].active_pane_id != id;
                    self.tabs[self.active].active_pane_id = id;
                    if changed {
                        // The cursor/active-pane highlight is painted before
                        // this click is applied; repaint once to switch it.
                        ctx.request_repaint();
                    }
                }
                if let Some(id) = close_pane {
                    if self.tabs[self.active].panes.len() > 1 {
                        self.tabs[self.active].remove_pane(id);
                        self.set_status(tr(Msg::PaneClosed).to_string());
                    }
                }
                if let Some(text) = copy_text {
                    ctx.copy_text(text);
                    statuses.push(tr(Msg::Copied).to_string());
                }
                for st in statuses {
                    self.set_status(st);
                }
            });
    }
    pub(super) fn measure_cell(&mut self, ui: &egui::Ui) {
        // Cell metrics only depend on the font size: skip the layout work on
        // frames where it hasn't changed (this runs every frame).
        if self.cell_font_size == Some(self.font_size) {
            return;
        }
        let font_id = FontId::monospace(self.font_size);
        let galley = ui
            .painter()
            .layout_no_wrap("M".to_string(), font_id.clone(), Color32::WHITE);
        self.cell_w = galley.rect.width().max(1.0);
        self.cell_h = (galley.rect.height() + 2.0).max(1.0);
        self.cell_font_size = Some(self.font_size);
    }

}
