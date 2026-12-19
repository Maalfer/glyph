//! Frame rendering: custom tab bar, the terminal grid and split panes.

#[cfg(target_os = "macos")]
use super::tabbar::TRAFFIC_LIGHTS_INSET;
#[cfg(not(target_os = "macos"))]
use super::tabbar::{window_control_button, WindowControl};
use super::keys::scroll_lines;
use super::panes::{layout_interact, CellPos, PaneOut};
use super::selection::{
    ghost_overlaps_text, normalize_selection, pos_to_cell, read_clipboard_text, selected_text,
};
use super::style::{blend_color, hover_overlay, to_color32, SUGGESTION};
use super::tabbar::{compute_tab_visuals, TAB_BAR_HEIGHT};
use crate::icons::{self, Icon};
use crate::session;
use crate::shortcuts::Action;
use crate::terminal::{Cell, MouseMode};
use eframe::egui::{self, Color32, FontId, Stroke};

use super::GlyphApp;

impl GlyphApp {
    pub(super) fn render_tab_bar(&mut self, ctx: &egui::Context) {
        let panel = to_color32(self.theme.panel);
        let term_bg = to_color32(self.theme.bg);
        let border = blend_color(to_color32(self.theme.fg), panel, 0.8);
        let text = to_color32(self.theme.fg);
        let accent = to_color32(self.theme.accent);
        // A tab double-click opens the rename modal; the bar background
        // double-click toggles maximize. Track it so both don't fire.
        let mut tab_double_clicked = false;
        let mut new_tab_clicked = false;
        let mut tab_bar_button_clicked = false;
        let bar_resp = egui::TopBottomPanel::top("tab_bar")
            .exact_height(TAB_BAR_HEIGHT)
            .frame(
                egui::Frame::NONE
                    .fill(panel)
                    .inner_margin(egui::Margin::symmetric(0, 0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let mut switch_to: Option<usize> = None;
                    let mut close_idx: Option<usize> = None;
                    let mut rename_idx: Option<usize> = None;
                    let mut uncolor_idx: Option<usize> = None;
                    let mut menu_split_cols = false;
                    let mut menu_split_rows = false;
                    let mut split_cols = false;
                    let mut split_rows = false;
                    let mut tab_state_changed = false;
                    // Drag-to-reorder state for this frame.
                    let mut tab_rects: Vec<egui::Rect> = Vec::new();
                    let mut drag_tab_idx: Option<usize> = self.drag_tab_idx;
                    let mut drag_started_idx: Option<usize> = None;
                    let mut drag_stopped = false;
                    let mut tab_animating = false;
                    let tab_click_now = ui.ctx().input(|i| i.time);

                    // On macOS the native traffic lights are drawn by AppKit
                    // over the top-left corner of this bar. Reserve their space
                    // so tabs never slide underneath them (in fullscreen the
                    // system hides the lights and tabs use the full width).
                    #[cfg(target_os = "macos")]
                    {
                        let fullscreen = ui.input(|i| i.viewport().fullscreen.unwrap_or(false));
                        ui.add_space(if fullscreen {
                            10.0
                        } else {
                            TRAFFIC_LIGHTS_INSET
                        });
                    }

                    let drag_pointer_x = ui
                        .input(|i| i.pointer.interact_pos().or_else(|| i.pointer.latest_pos()))
                        .map(|p| p.x);
                    let scroll_output = egui::ScrollArea::horizontal()
                        .id_salt("tabs_scroll")
                        .scroll_bar_visibility(egui::containers::scroll_area::ScrollBarVisibility::AlwaysHidden)
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            let bar_h = TAB_BAR_HEIGHT;
                            for (i, tab) in self.tabs.iter().enumerate() {
                                let active = i == self.active;
                                let title = tab.display_title();
                                let short = if title.chars().count() > 24 {
                                    let mut s: String = title.chars().take(22).collect();
                                    s.push('…');
                                    s
                                } else {
                                    title
                                };

                                let font_id = FontId::monospace(14.5);
                                let measure_galley = ui.painter().layout_no_wrap(
                                    short.clone(),
                                    font_id.clone(),
                                    text,
                                );

                                let icon_slot = 24.0;
                                let icon_area = icon_slot + 12.0; // only close button
                                let pad_x = 18.0;
                                let width = pad_x + measure_galley.size().x + icon_area + pad_x;
                                let height = bar_h;
                                let (rect, tab_resp) = ui.allocate_exact_size(
                                    egui::vec2(width, height),
                                    egui::Sense::click_and_drag(),
                                );
                                tab_rects.push(rect);
                                // FLIP animation: ease this tab's painted
                                // left edge toward its layout slot so
                                // reorders/opens/closes slide smoothly.
                                // Hit-testing stays on the layout rect;
                                // only painting is offset. The tab being
                                // dragged instead follows the pointer from
                                // the grab point, and its FLIP entry tracks
                                // the painted spot so dropping glides it
                                // into its slot from under the cursor.
                                let follow_dx: Option<f32> =
                                    if drag_tab_idx == Some(i) {
                                        match (
                                            self.drag_follow_start_pos,
                                            self.drag_follow_origin_left,
                                            drag_pointer_x,
                                        ) {
                                            (Some(sp), Some(ol), Some(px)) => {
                                                Some(ol + (px - sp) - rect.left())
                                            }
                                            _ => None,
                                        }
                                    } else {
                                        None
                                    };
                                let visual_left = {
                                    let entry =
                                        self.tab_anim_left.entry(tab.id).or_insert(rect.left());
                                    if let Some(dx) = follow_dx {
                                        *entry = rect.left() + dx;
                                    } else {
                                        let dt = ui.input(|i| i.stable_dt).clamp(0.0, 0.05);
                                        let t = 1.0 - (-22.0f32 * dt).exp();
                                        *entry += (rect.left() - *entry) * t;
                                        if (*entry - rect.left()).abs() < 0.5 {
                                            *entry = rect.left();
                                        }
                                    }
                                    *entry
                                };
                                let anim_dx = visual_left - rect.left();
                                if anim_dx.abs() >= 0.5 {
                                    tab_animating = true;
                                }
                                let draw_rect = rect.translate(egui::vec2(anim_dx, 0.0));
                                // Paint the dragged tab on its own layer so
                                // it slides over neighbours while following.
                                let painter = if follow_dx.is_some() {
                                    ui.painter().clone().with_layer_id(egui::LayerId::new(
                                        egui::Order::Foreground,
                                        egui::Id::new(("tab_drag_follow", tab.id)),
                                    ))
                                } else {
                                    ui.painter().clone()
                                };
                                let hovered = tab_resp.hovered();
                                let show_icons = active || hovered;
                                let vis = compute_tab_visuals(
                                    active,
                                    hovered,
                                    tab.color,
                                    panel,
                                    term_bg,
                                    text,
                                    accent,
                                );

                                painter.rect_filled(draw_rect, 0.0, vis.bg);

                                // Subtle vertical separator on inactive tabs; active tab paints its own frame.
                                if !active {
                                    painter.line_segment(
                                        [draw_rect.right_top(), draw_rect.right_bottom()],
                                        Stroke::new(1.0_f32, blend_color(border, panel, 0.55)),
                                    );
                                }

                                if let Some(top_color) = vis.top_accent {
                                    let accent_rect = egui::Rect::from_min_max(
                                        draw_rect.left_top(),
                                        egui::pos2(draw_rect.right(), draw_rect.top() + 3.0),
                                    );
                                    painter.rect_filled(accent_rect, 0.0, top_color);
                                }
                                if let Some(edge_color) = vis.side_border {
                                    let stroke = Stroke::new(1.0_f32, edge_color);
                                    painter
                                        .line_segment([draw_rect.left_top(), draw_rect.left_bottom()], stroke);
                                    painter
                                        .line_segment([draw_rect.right_top(), draw_rect.right_bottom()], stroke);
                                }
                                // The tab being dragged gets a stronger
                                // top accent so the grab is visible.
                                if drag_tab_idx == Some(i) {
                                    let grab_rect = egui::Rect::from_min_max(
                                        draw_rect.left_top(),
                                        egui::pos2(draw_rect.right(), draw_rect.top() + 3.0),
                                    );
                                    painter.rect_filled(grab_rect, 0.0, accent);
                                }

                                // title
                                painter.text(
                                    egui::pos2(draw_rect.left() + pad_x, draw_rect.center().y),
                                    egui::Align2::LEFT_CENTER,
                                    short,
                                    font_id,
                                    vis.text,
                                );

                                // action icon inside the tab (right side): only close
                                let icons_color = vis.text;
                                let icons_origin = rect.right() - icon_slot - 10.0;
                                let mut icon_clicked = false;
                                let slot_rect = egui::Rect::from_min_size(
                                    egui::pos2(icons_origin, rect.top()),
                                    egui::vec2(icon_slot, height),
                                );
                                let icon_id = ui.id().with(("tab_action", i, "close"));
                                let icon_resp = ui
                                    .interact(slot_rect, icon_id, egui::Sense::CLICK)
                                    .on_hover_text(if self.tabs.len() == 1 {
                                        "Cerrar terminal"
                                    } else {
                                        "Cerrar pestaña"
                                    });
                                if show_icons {
                                    let paint_slot =
                                        slot_rect.translate(egui::vec2(anim_dx, 0.0));
                                    if icon_resp.hovered() {
                                        let hover_rect = egui::Rect::from_center_size(
                                            paint_slot.center(),
                                            egui::vec2(20.0, 20.0),
                                        );
                                        painter.rect_filled(
                                            hover_rect,
                                            5.0,
                                            hover_overlay(panel, 18),
                                        );
                                    }
                                    let icon_rect = egui::Rect::from_center_size(
                                        paint_slot.center(),
                                        egui::vec2(15.0, 15.0),
                                    );
                                    icons::paint(
                                        &painter,
                                        Icon::Close,
                                        icon_rect,
                                        icons_color,
                                    );
                                }
                                if icon_resp.clicked_by(egui::PointerButton::Primary) {
                                    icon_clicked = true;
                                    close_idx = Some(i);
                                    tab_bar_button_clicked = true;
                                }

                                // Right-click context menu on tab
                                let mut menu_rename = false;
                                let mut menu_uncolor = false;
                                let mut menu_close = false;
                                tab_resp.context_menu(|ui| {
                                    ui.set_min_width(170.0);
                                    if ui.button("Renombrar pestaña").clicked() {
                                        menu_rename = true;
                                        ui.close_menu();
                                    }
                                    ui.separator();
                                    if ui.button("Dividir lado a lado").clicked() {
                                        menu_split_cols = true;
                                        ui.close_menu();
                                    }
                                    if ui.button("Dividir arriba y abajo").clicked() {
                                        menu_split_rows = true;
                                        ui.close_menu();
                                    }
                                    if tab.color.is_some() {
                                        ui.separator();
                                        if ui.button("Quitar color").clicked() {
                                            menu_uncolor = true;
                                            ui.close_menu();
                                        }
                                    }
                                    ui.separator();
                                    if ui.button("Cerrar pestaña").clicked() {
                                        menu_close = true;
                                        ui.close_menu();
                                    }
                                });
                                if menu_rename {
                                    rename_idx = Some(i);
                                }
                                if menu_uncolor {
                                    uncolor_idx = Some(i);
                                }
                                if menu_split_cols {
                                    split_cols = true;
                                }
                                if menu_split_rows {
                                    split_rows = true;
                                }
                                if menu_close {
                                    close_idx = Some(i);
                                }

                                if !icon_clicked && tab_resp.drag_started() {
                                    drag_tab_idx = Some(i);
                                    drag_started_idx = Some(i);
                                    self.last_tab_click = None;
                                }
                                if !icon_clicked && tab_resp.drag_stopped() {
                                    drag_stopped = true;
                                }

                                if !icon_clicked
                                    && tab_resp.clicked_by(egui::PointerButton::Primary)
                                {
                                    // Manual double-click detection (two
                                    // quick clicks at nearly the same spot
                                    // on the same tab). egui's built-in
                                    // count also fires triple-clicks and
                                    // keeps counting across a modal
                                    // open/close, which made a single click
                                    // on the already-active tab reopen the
                                    // editor — too sensitive. A lone click
                                    // just activates/focuses the tab.
                                    let click_pos = tab_resp.interact_pointer_pos();
                                    let is_double = matches!(
                                        (self.last_tab_click, click_pos),
                                        (Some((last_id, last_time, last_pos)), Some(pos))
                                            if last_id == tab.id
                                                && tab_click_now - last_time <= 0.5
                                                && pos.distance(last_pos) <= 24.0
                                    );
                                    if is_double {
                                        rename_idx = Some(i);
                                        tab_double_clicked = true;
                                        self.last_tab_click = None;
                                    } else {
                                        switch_to = Some(i);
                                        if let Some(pos) = click_pos {
                                            self.last_tab_click =
                                                Some((tab.id, tab_click_now, pos));
                                        }
                                    }
                                }
                            }

                            // "+" new tab button next to last tab
                            let plus_w = 56.0;
                            let (plus_rect, plus_resp) = ui
                                .allocate_exact_size(egui::vec2(plus_w, bar_h), egui::Sense::CLICK);
                            let plus_hover = plus_resp.hovered();
                            let plus_bg = if plus_hover {
                                hover_overlay(panel, 10)
                            } else {
                                Color32::TRANSPARENT
                            };
                            ui.painter().rect_filled(plus_rect, 0.0, plus_bg);
                            ui.painter().line_segment(
                                [plus_rect.right_top(), plus_rect.right_bottom()],
                                Stroke::new(1.0, blend_color(border, panel, 0.55)),
                            );
                            let plus_icon_rect = egui::Rect::from_center_size(
                                plus_rect.center(),
                                egui::vec2(16.0, 16.0),
                            );
                            icons::paint(
                                ui.painter(),
                                Icon::Plus,
                                plus_icon_rect,
                                if plus_hover { accent } else { text },
                            );
                            if plus_resp
                                .on_hover_text(format!(
                                    "Nueva pestaña ({})",
                                    self.shortcuts.binding(Action::NewTab).display()
                                ))
                                .clicked_by(egui::PointerButton::Primary)
                            {
                                new_tab_clicked = true;
                                tab_bar_button_clicked = true;
                            }
                        });

                    // On macOS the window controls are the native traffic
                    // lights and Ajustes lives in the native menu bar, so the
                    // custom buttons are only drawn on Linux/Windows.
                    #[cfg(not(target_os = "macos"))]
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        // Window controls (integrated)
                        let btn_h = ui.available_height();
                        let btn_size = egui::vec2(52.0, btn_h);
                        let close_resp =
                            window_control_button(ui, btn_size, WindowControl::Close, panel, text);
                        let max_resp =
                            window_control_button(ui, btn_size, WindowControl::Maximize, panel, text);
                        let min_resp =
                            window_control_button(ui, btn_size, WindowControl::Minimize, panel, text);

                        if close_resp.clicked_by(egui::PointerButton::Primary) {
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                            tab_bar_button_clicked = true;
                        }
                        if max_resp.clicked_by(egui::PointerButton::Primary) {
                            let maximized = ui.input(|i| i.viewport().maximized.unwrap_or(false));
                            ui.ctx()
                                .send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
                            tab_bar_button_clicked = true;
                        }
                        if min_resp.clicked_by(egui::PointerButton::Primary) {
                            ui.ctx()
                                .send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                            tab_bar_button_clicked = true;
                        }

                        let (gear_rect, gear_resp) =
                            ui.allocate_exact_size(egui::vec2(50.0, ui.available_height()), egui::Sense::CLICK);
                        let hovered = gear_resp.hovered();
                        if hovered {
                            ui.painter()
                                .rect_filled(gear_rect, 0.0, hover_overlay(panel, 10));
                        }
                        ui.painter().line_segment(
                            [gear_rect.left_top(), gear_rect.left_bottom()],
                            Stroke::new(1.0_f32, blend_color(border, panel, 0.55)),
                        );
                        let icon_rect = egui::Rect::from_center_size(
                            gear_rect.center(),
                            egui::vec2(16.0, 16.0),
                        );
                        icons::paint(
                            &ui.painter(),
                            Icon::Gear,
                            icon_rect,
                            if hovered { accent } else { text },
                        );
                        if gear_resp
                            .on_hover_text(format!(
                                "Ajustes ({})",
                                self.shortcuts.binding(Action::OpenSettings).display()
                            ))
                            .clicked_by(egui::PointerButton::Primary)
                        {
                            self.show_settings = !self.show_settings;
                            tab_bar_button_clicked = true;
                        }
                    });

                    // Scrolling the tab strip snaps the FLIP animation to
                    // the slots (no trailing lag while scrolling), and
                    // stale per-tab animation entries are pruned.
                    if (scroll_output.state.offset.x - self.last_tab_scroll_offset).abs() > 0.5 {
                        for (idx, rect) in tab_rects.iter().enumerate() {
                            if let Some(tab) = self.tabs.get(idx) {
                                self.tab_anim_left.insert(tab.id, rect.left());
                            }
                        }
                        tab_state_changed = true;
                    }
                    self.last_tab_scroll_offset = scroll_output.state.offset.x;
                    self.tab_anim_left
                        .retain(|id, _| self.tabs.iter().any(|t| t.id == *id));
                    if tab_animating {
                        ctx.request_repaint_after(std::time::Duration::from_millis(16));
                    }

                    // Drag-to-reorder: grabbing a tab activates it, then
                    // it swaps past every tab whose centre the pointer
                    // has crossed (among the other tabs' current rects).
                    if let Some(started) = drag_started_idx {
                        self.active = started;
                        tab_state_changed = true;
                        // Anchor the follow-the-pointer painting at the
                        // grab point and the tab's pre-drag slot.
                        self.drag_follow_start_pos = drag_pointer_x;
                        self.drag_follow_origin_left =
                            tab_rects.get(started).map(|r| r.left());
                    }
                    if let Some(mut drag_idx) = drag_tab_idx {
                        if let Some(pos) = ctx
                            .input(|i| i.pointer.interact_pos().or_else(|| i.pointer.latest_pos()))
                        {
                            let in_bar_y = tab_rects
                                .get(drag_idx)
                                .map(|r| pos.y >= r.top() && pos.y <= r.bottom())
                                .unwrap_or(false);
                            if in_bar_y {
                                let mut target = 0usize;
                                for (j, rect) in tab_rects.iter().enumerate() {
                                    if j != drag_idx && pos.x > rect.center().x {
                                        target += 1;
                                    }
                                }
                                if target != drag_idx && target < self.tabs.len() {
                                    self.move_tab(drag_idx, target);
                                    drag_idx = target;
                                    tab_state_changed = true;
                                }
                            }
                        }
                        self.drag_tab_idx = if drag_stopped {
                            None
                        } else {
                            Some(drag_idx)
                        };
                        if drag_stopped {
                            // FLIP entry already tracks the painted spot,
                            // so the tab now glides into its slot.
                            self.drag_follow_start_pos = None;
                            self.drag_follow_origin_left = None;
                        }
                        if self.drag_tab_idx.is_some() {
                            ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
                        }
                    }

                    if split_cols {
                        self.split_active_pane(true);
                        tab_state_changed = true;
                    }
                    if split_rows {
                        self.split_active_pane(false);
                        tab_state_changed = true;
                    }
                    if new_tab_clicked {
                        self.new_tab();
                        tab_state_changed = true;
                    }
                    if let Some(i) = switch_to {
                        self.active = i;
                        tab_state_changed = true;
                    }
                    if let Some(i) = close_idx {
                        self.active = i;
                        self.close_tab();
                        tab_state_changed = true;
                    }
                    if let Some(i) = uncolor_idx {
                        self.tabs[i].color = None;
                        self.set_status("Color de pestaña quitado".to_string());
                        tab_state_changed = true;
                    }
                    if let Some(i) = rename_idx {
                        self.open_tab_edit_modal(i);
                        tab_state_changed = true;
                    }
                    if tab_state_changed {
                        // Tab state is applied after the bar and terminal were
                        // laid out for this frame. Schedule one follow-up frame
                        // so the new selection/new/closed tab is visible
                        // immediately instead of waiting for the next input
                        // event (idle windows intentionally schedule no frames).
                        ctx.request_repaint();
                    }
                });
            })
            .response;

        // Allow dragging/maximize by interacting with top bar empty space.
        // Send StartDrag only once per gesture to avoid X11 "stuck drag".
        let bar_rect = bar_resp.rect;
        let pointer_pos = ctx.input(|i| i.pointer.interact_pos().or_else(|| i.pointer.latest_pos()));
        let in_bar = pointer_pos.map(|p| bar_rect.contains(p)).unwrap_or(false);
        let primary_down = ctx.input(|i| i.pointer.primary_down());
        let fresh_press = ctx.input(|i| i.pointer.primary_pressed());
        let double_clicked = ctx.input(|i| {
            i.pointer
                .button_double_clicked(egui::PointerButton::Primary)
        });
        let wants_pointer = ctx.wants_pointer_input();
        // Right-side window controls (gear + min/max/close) are interactive
        // on non-macOS; don't let a double-click there trigger a bar toggle.
        #[cfg(not(target_os = "macos"))]
        let over_window_controls = pointer_pos
            .map(|p| p.x >= bar_rect.right() - 206.0)
            .unwrap_or(false);
        #[cfg(target_os = "macos")]
        let over_window_controls = false;
        // Re-arm on a fresh press or when the button is up. On X11 the WM can
        // swallow the release while a _NET_WM_MOVERESIZE grab is active, so we
        // never rely on seeing the release to allow the next drag.
        if !primary_down || fresh_press {
            self.dragging_window = false;
        }
        if !primary_down {
            self.drag_press_pos = None;
        }
        if in_bar {
            // Double-click maximize is only for empty bar background.
            // Skip when a tab double-click (rename) or any bar button
            // (close/+ /gear/window controls) was the actual target.
            if double_clicked
                && !tab_double_clicked
                && !new_tab_clicked
                && !tab_bar_button_clicked
                && !over_window_controls
            {
                self.dragging_window = false;
                self.drag_press_pos = None;
                // Double-clicking the bar zooms the window on every platform:
                // it fills the work area without entering fullscreen. winit
                // maps Maximized to the native NSWindow zoom on macOS, which
                // is the classic title-bar double-click behavior; toggling
                // fullscreen here broke the expected maximize/restore cycle.
                // While already in fullscreen, double-click leaves it.
                let (fullscreen, maximized) = ctx.input(|i| {
                    (
                        i.viewport().fullscreen.unwrap_or(false),
                        i.viewport().maximized.unwrap_or(false),
                    )
                });
                if fullscreen {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
                } else {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
                }
            } else if !wants_pointer {
                if fresh_press {
                    // Remember where the press started; the native drag only
                    // begins once the pointer moves, so a double-click (two quick
                    // presses without movement) still reaches egui instead of
                    // being swallowed by the OS drag grab.
                    if let Some(p) = pointer_pos {
                        self.drag_press_pos = Some(p);
                    }
                } else if primary_down {
                    if let (Some(start), Some(p)) = (self.drag_press_pos, pointer_pos) {
                        if p.distance(start) >= 5.0 {
                            self.drag_press_pos = None;
                            self.dragging_window = true;
                            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                        }
                    }
                }
            }
        }
    }
    pub(super) fn render_terminal(&mut self, ctx: &egui::Context) {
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
                        format!("Suelta para insertar {count} rutas")
                    } else {
                        "Suelta para insertar la ruta".to_string()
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
                        self.set_status("Panel cerrado".to_string());
                    }
                }
                if let Some(text) = copy_text {
                    ctx.copy_text(text);
                    statuses.push("Contenido copiado".to_string());
                }
                for st in statuses {
                    self.set_status(st);
                }
            });
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_pane(
        &mut self,
        ui: &egui::Ui,
        painter: &egui::Painter,
        pane_id: usize,
        rect: egui::Rect,
        tab_index: usize,
        ctrl: bool,
        scroll_delta: f32,
    ) -> PaneOut {
        let mut out = PaneOut::default();
        let is_active = self.tabs[tab_index].active_pane_id == pane_id;
        let multiple_panes = self.tabs[tab_index].panes.len() > 1;
        let overlays_open = self.show_settings || self.rename_open || self.split_open;
        let copy_on_select = self.copy_on_select;
        let cursor_style = self.cursor_style.clone();
        let window_focused = ui.ctx().input(|i| i.focused);
        let theme = self.theme.clone();
        let font_id = FontId::monospace(self.font_size);
        let cell_w = self.cell_w;
        let cell_h = self.cell_h;
        let Some(pane) = self.tabs[tab_index].pane_mut(pane_id) else {
            return out;
        };

        // Fit the grid inside the padded area and round down: rounding up (or
        // ignoring the padding) pushed the last row past the pane edge,
        // clipping the bottom of the final line against the window border.
        let cell_pad = 6.0_f32;
        let cols = (((rect.width() - 2.0 * cell_pad) / cell_w).floor() as usize).max(10);
        let rows = (((rect.height() - 2.0 * cell_pad) / cell_h).floor() as usize).max(4);
        if pane.last_cols != cols || pane.last_rows != rows {
            pane.last_cols = cols;
            pane.last_rows = rows;
            pane.term.resize(cols, rows);
            let _ = pane.pty.resize(cols as u16, rows as u16);
        }

        // Center the leftover space within the padded area so every edge keeps
        // at least `cell_pad` of margin.
        let grid_w = cols as f32 * cell_w;
        let grid_h = rows as f32 * cell_h;
        let slack_x = ((rect.width() - grid_w - 2.0 * cell_pad) * 0.5).max(0.0);
        let slack_y = ((rect.height() - grid_h - 2.0 * cell_pad) * 0.5).max(0.0);
        let origin = rect.min + egui::vec2(slack_x + cell_pad, slack_y + cell_pad);

        let pane_resp = ui.interact(
            rect,
            egui::Id::new(("glyph_pane", tab_index, pane.id)),
            egui::Sense::CLICK | egui::Sense::DRAG,
        );
        if pane_resp.clicked_by(egui::PointerButton::Primary) {
            // ⌘/Ctrl+click on a URL opens it in the browser; plain clicks
            // keep focusing the pane and selecting text.
            if ui.input(|i| i.modifiers.command) {
                if let Some(pos) = pane_resp.interact_pointer_pos() {
                    let cell = pos_to_cell(pos, origin, cell_w, cell_h, cols, rows);
                    if let Some(url) = crate::session::url_at_cell(&pane.term, cell.row, cell.col)
                    {
                        crate::session::open_external_url(&url);
                        out.status = Some(format!("Abriendo {url}"));
                    }
                }
            }
            out.focus = true;
        }

        let bg = to_color32(theme.bg);

        // Wheel: app mouse reporting > alternate scroll > local scrollback
        if !ctrl && scroll_delta != 0.0 && pane_resp.hovered() {
            // Turn the smoothed pixel delta into whole lines, keeping the
            // remainder for the next frame. egui spreads a wheel notch over
            // many frames; rounding each frame up to a minimum of one line
            // (and multiplying by 3) made a single notch jump dozens of lines.
            let lines = scroll_lines(&mut pane.scroll_accum, scroll_delta, cell_h);
            let mouse_reporting = pane.term.mouse_mode != MouseMode::None;
            let in_alt = pane.term.alt_screen.is_some();
            if lines == 0 {
                // Sub-line movement: just keep accumulating.
            } else if mouse_reporting {
                let (mode, enc) = (pane.term.mouse_mode, pane.term.mouse_encoding);
                let (col, row) = ui
                    .input(|i| i.pointer.interact_pos().or_else(|| i.pointer.hover_pos()))
                    .map(|p| {
                        let c = pos_to_cell(p, origin, cell_w, cell_h, cols, rows);
                        (c.col, c.row)
                    })
                    .unwrap_or((0, 0));
                let mods = ui.input(|i| i.modifiers);
                let button = if scroll_delta > 0.0 { 64u8 } else { 65u8 };
                for _ in 0..lines {
                    if let Some(b) =
                        session::encode_mouse_event(mode, enc, button, col, row, true, false, mods)
                    {
                        let _ = pane.pty.write(&b);
                    }
                    if let Some(b) =
                        session::encode_mouse_event(mode, enc, button, col, row, false, false, mods)
                    {
                        let _ = pane.pty.write(&b);
                    }
                }
            } else if in_alt {
                // Alternate scroll: en pantalla alterna la rueda mueve la app
                let seq: &[u8] = if scroll_delta > 0.0 { b"\x1b[A" } else { b"\x1b[B" };
                for _ in 0..lines {
                    let _ = pane.pty.write(seq);
                }
            } else if scroll_delta > 0.0 {
                pane.term.scroll_view_up(lines);
                pane.sel_start = None;
                pane.sel_end = None;
            } else {
                pane.term.scroll_view_down(lines);
                pane.sel_start = None;
                pane.sel_end = None;
            }
        }

        // Mouse reporting: forward clicks/motion to this pane's PTY
        let mouse_reporting = pane.term.mouse_mode != MouseMode::None;
        if mouse_reporting {
            let (pos, mods, pp, pr, sp, sr, mp, mr, pdown) = ui.input(|i| {
                (
                    i.pointer.interact_pos().or_else(|| i.pointer.latest_pos()),
                    i.modifiers,
                    i.pointer.primary_pressed(),
                    i.pointer.primary_released(),
                    i.pointer.secondary_pressed(),
                    i.pointer.secondary_released(),
                    i.pointer.button_pressed(egui::PointerButton::Middle),
                    i.pointer.button_released(egui::PointerButton::Middle),
                    i.pointer.primary_down(),
                )
            });
            if let Some(pos) = pos {
                if rect.contains(pos) {
                    let cell = pos_to_cell(pos, origin, cell_w, cell_h, cols, rows);
                    let mode = pane.term.mouse_mode;
                    let enc = pane.term.mouse_encoding;

                    if pane.last_mouse_cell != Some((cell.col, cell.row)) {
                        let motion_active = matches!(mode, MouseMode::AnyEvent)
                            || (matches!(mode, MouseMode::ButtonEvent) && pdown);
                        if motion_active {
                            if let Some(b) = session::encode_mouse_event(
                                mode, enc, 0, cell.col, cell.row, true, true, mods,
                            ) {
                                let _ = pane.pty.write(&b);
                            }
                        }
                        pane.last_mouse_cell = Some((cell.col, cell.row));
                    }

                    let buttons = [(0u8, pp, pr), (1u8, mp, mr), (2u8, sp, sr)];
                    for (button, pressed, released) in buttons {
                        if pressed {
                            if let Some(b) = session::encode_mouse_event(
                                mode, enc, button, cell.col, cell.row, true, false, mods,
                            ) {
                                let _ = pane.pty.write(&b);
                            }
                        }
                        if released {
                            if let Some(b) = session::encode_mouse_event(
                                mode, enc, button, cell.col, cell.row, false, false, mods,
                            ) {
                                let _ = pane.pty.write(&b);
                            }
                        }
                    }
                }
            }
        } else {
            // Local selection (only meaningful when the app isn't eating the mouse)
            // Double-click selects a word; triple-click selects the whole
            // line content excluding the prompt (like editors, but the
            // prompt is not part of the command worth copying).
            if pane_resp.double_clicked() || pane_resp.triple_clicked() {
                if let Some(pos) = pane_resp.interact_pointer_pos().or_else(|| ui.input(|i| i.pointer.interact_pos())) {
                    let cell = pos_to_cell(pos, origin, cell_w, cell_h, cols, rows);
                    let lines = pane.term.visible_lines_ref();
                    if let Some((Some(line), _)) = lines.get(cell.row) {
                        let (start, end) = if pane_resp.triple_clicked() {
                            crate::session::line_content_range(line)
                        } else {
                            crate::session::word_range_at(line, cell.col)
                        };
                        if start != end || (start < line.len() && line[start].c != ' ') {
                            pane.sel_start = Some(CellPos { row: cell.row, col: start });
                            pane.sel_end = Some(CellPos { row: cell.row, col: end });
                            if copy_on_select {
                                let text = selected_text(
                                    &pane.term,
                                    CellPos { row: cell.row, col: start },
                                    CellPos { row: cell.row, col: end },
                                );
                                if !text.trim().is_empty() {
                                    out.copy_text = Some(text);
                                }
                            }
                        } else {
                            pane.sel_start = None;
                            pane.sel_end = None;
                        }
                    }
                }
            } else if pane_resp.drag_started() {
                if let Some(pos) = pane_resp.interact_pointer_pos() {
                    let cell = pos_to_cell(pos, origin, cell_w, cell_h, cols, rows);
                    pane.sel_start = Some(cell);
                    pane.sel_end = Some(cell);
                }
            }
            // Extend selection while dragging. Also auto-scroll when the pointer is
            // held above/below the grid so drag-selection can reach scrollback lines.
            let selection_drag_active = pane.sel_start.is_some()
                && ui.input(|i| i.pointer.primary_down())
                && (pane_resp.dragged() || pane_resp.is_pointer_button_down_on());
            if selection_drag_active {
                if let Some(pos) = ui.input(|i| {
                    i.pointer
                        .interact_pos()
                        .or_else(|| i.pointer.latest_pos())
                        .or_else(|| i.pointer.hover_pos())
                }) {
                    let top_edge = origin.y;
                    let bottom_edge = origin.y + rows as f32 * cell_h;
                    let outside_vertically = pos.y < top_edge || pos.y > bottom_edge;
                    let moved = pane_resp.dragged() || outside_vertically
                        || pane.sel_start != pane.sel_end;
                    if moved {
                        let mut scroll_delta_rows: isize = 0;
                        let can_scroll = pane.term.alt_screen.is_none();
                        if can_scroll && pos.y < top_edge && pane.term.scroll_offset < pane.term.scrollback.len() {
                            let dist = (top_edge - pos.y).max(0.0);
                            let lines = ((dist / cell_h).ceil() as usize).clamp(1, 5);
                            let before = pane.term.scroll_offset;
                            pane.term.scroll_view_up(lines);
                            scroll_delta_rows = (pane.term.scroll_offset - before) as isize;
                        } else if can_scroll && pos.y > bottom_edge && pane.term.scroll_offset > 0 {
                            let dist = (pos.y - bottom_edge).max(0.0);
                            let lines = ((dist / cell_h).ceil() as usize).clamp(1, 5);
                            let before = pane.term.scroll_offset;
                            pane.term.scroll_view_down(lines);
                            scroll_delta_rows = pane.term.scroll_offset as isize - before as isize;
                        }

                        // Selection coordinates are in visible-grid rows. When the view
                        // scrolls, anchor the start to the same content by shifting it too.
                        if scroll_delta_rows != 0 {
                            if let Some(start) = pane.sel_start {
                                let r = start.row as isize + scroll_delta_rows;
                                let r = r.clamp(0, rows.saturating_sub(1) as isize) as usize;
                                pane.sel_start = Some(CellPos { row: r, col: start.col });
                            }
                        }

                        let clamped_y = pos.y.clamp(origin.y, bottom_edge - 0.001);
                        let clamped_pos = egui::pos2(pos.x, clamped_y);
                        let cell = pos_to_cell(clamped_pos, origin, cell_w, cell_h, cols, rows);
                        pane.sel_end = Some(cell);

                        if outside_vertically {
                            // Keep repainting while the pointer is held outside the grid
                            // so scrolling continues even without pointer movement.
                            ui.ctx().request_repaint();
                        }
                    }
                }
            }
            if pane_resp.drag_stopped() {
                let has_sel = match (pane.sel_start, pane.sel_end) {
                    (Some(s), Some(e)) if s != e => {
                        !selected_text(&pane.term, s, e).trim().is_empty()
                    }
                    _ => false,
                };
                if !has_sel {
                    pane.sel_start = None;
                    pane.sel_end = None;
                } else if copy_on_select {
                    let text = match (pane.sel_start, pane.sel_end) {
                        (Some(s), Some(e)) if s != e => selected_text(&pane.term, s, e),
                        _ => String::new(),
                    };
                    out.copy_text = Some(text);
                }
            }
            if pane_resp.clicked()
                && !pane_resp.double_clicked()
                && !pane_resp.triple_clicked()
            {
                pane.sel_start = None;
                pane.sel_end = None;
            }
        }

        // After ↑/↓ history navigation, the shell has redrawn the
        // recalled line: resync the local mirror from the screen (and
        // refresh the ghost suggestion from the synced text).
        if pane.sync_line_from_screen && pane.term.alt_screen.is_none() {
            pane.sync_line_from_screen = false;
            let cursor_row = pane.term.cursor.row;
            pane.line = crate::session::input_line_text(&pane.term, cursor_row);
            pane.update_suggestion();
        }

        // Resync the line mirror from the screen so the ghost suggestion
        // stays precise: shell-side edits the mirror never sees
        // (Ctrl-W/U/K, shell Tab completion, mid-line edits) otherwise
        // make it stale or misaligned. Gated on a detected prompt (or a
        // blank line) so output lines from running programs are not
        // mistaken for input. Done before the row loop borrows the
        // terminal for painting.
        if !pane.sensitive_input && pane.term.alt_screen.is_none() {
            let term_row = pane.term.cursor.row.min(pane.term.rows.saturating_sub(1));
            let prompt_detected = {
                let row_line = &pane.term.screen[term_row];
                match row_line.iter().rposition(|c| c.c != ' ') {
                    Some(end) => {
                        crate::session::prompt_content_start(row_line, end).is_some()
                    }
                    None => true,
                }
            };
            if prompt_detected {
                pane.line = crate::session::input_line_text(&pane.term, term_row);
                let cursor_at_end = {
                    let row_line = &pane.term.screen[term_row];
                    let after = pane.term.cursor.col.min(row_line.len());
                    !row_line[after..].iter().any(|c| c.c != ' ')
                };
                if cursor_at_end {
                    pane.update_suggestion();
                } else {
                    pane.suggestion = None;
                }
            }
        }

        // Selection highlight range: the exact selection, normalized so the
        // highlight always matches the copied text cell-for-cell (no easing
        // — an animated highlight floated mid-word after double-click and
        // never looked delimited).
        let sel_display: Option<((f32, f32), (f32, f32))> =
            match (pane.sel_start, pane.sel_end) {
                (Some(ss), Some(se)) => {
                    let (s, e) = normalize_selection(ss, se);
                    Some((
                        (s.row as f32, s.col as f32),
                        (e.row as f32, e.col as f32),
                    ))
                }
                _ => None,
            };

        // Paint rows
        let lines = pane.term.visible_lines_ref();
        for (row_idx, (line_opt, is_cursor_line)) in lines.iter().enumerate() {
            let empty_row: Vec<Cell> = Vec::new();
            let line: &[Cell] = line_opt.map(|l| l).unwrap_or(&empty_row);
            let y = origin.y + row_idx as f32 * cell_h;

            // background runs
            let mut col = 0usize;
            while col < line.len() {
                let bgc = line[col].effective_bg();
                let start = col;
                while col < line.len() && line[col].effective_bg() == bgc {
                    col += 1;
                }
                if bgc != theme.bg {
                    let x0 = origin.x + start as f32 * cell_w;
                    let x1 = origin.x + col as f32 * cell_w;
                    painter.rect_filled(
                        egui::Rect::from_min_max(
                            egui::pos2(x0, y),
                            egui::pos2(x1, y + cell_h),
                        ),
                        0.0,
                        to_color32(bgc),
                    );
                }
            }

            // selection highlight (exact selection range, cell-aligned)
            if let Some(((ds_row, ds_col), (de_row, de_col))) = sel_display {
                let r0 = ds_row.floor();
                let r1 = de_row.floor();
                let row_f = row_idx as f32;
                if row_f >= r0 && row_f <= r1 {
                    let start_col = if row_f == r0 { ds_col.max(0.0) } else { 0.0 };
                    let end_col = if row_f == r1 {
                        de_col.min(cols.saturating_sub(1) as f32)
                    } else {
                        cols.saturating_sub(1) as f32
                    };
                    let x0 = origin.x + start_col * cell_w;
                    let x1 = (origin.x + (end_col + 1.0) * cell_w)
                        .min(origin.x + cols as f32 * cell_w);
                    if x1 > x0 + 0.5 {
                        let sel = to_color32(theme.selection);
                        painter.rect_filled(
                            egui::Rect::from_min_max(
                                egui::pos2(x0, y),
                                egui::pos2(x1, y + cell_h),
                            ),
                            0.0,
                            Color32::from_rgba_unmultiplied(sel.r(), sel.g(), sel.b(), 110),
                        );
                    }
                }
            }

            // text runs (batched)
            let default_fg = theme.fg;
            let mut col = 0usize;
            let line_len = line.len();
            while col < line_len {
                let cell = &line[col];
                if cell.c == ' '
                    && cell.effective_fg() == default_fg
                    && !cell.italic
                    && !cell.underline
                {
                    col += 1;
                    continue;
                }
                let color = to_color32(cell.effective_fg());
                let fmt = egui::TextFormat {
                    font_id: font_id.clone(),
                    color,
                    italics: cell.italic,
                    underline: if cell.underline {
                        Stroke::new(1.0_f32, color)
                    } else {
                        Stroke::NONE
                    },
                    ..Default::default()
                };
                let fg = cell.effective_fg();
                let (ital, und) = (cell.italic, cell.underline);
                let mut job = egui::text::LayoutJob::default();
                let mut text_buf = String::new();
                cell.push_text(&mut text_buf);
                job.append(&text_buf, 0.0, fmt.clone());
                let start = col;
                col += 1;
                while col < line_len {
                    let c = &line[col];
                    if c.effective_fg() == fg && c.italic == ital && c.underline == und {
                        text_buf.clear();
                        c.push_text(&mut text_buf);
                        job.append(&text_buf, 0.0, fmt.clone());
                        col += 1;
                    } else {
                        break;
                    }
                }
                let galley = painter.layout_job(job);
                let x = origin.x + start as f32 * cell_w;
                painter.galley(egui::pos2(x, y), galley, color);
            }

            // cursor + suggestion ghost (active pane only)
            let display = pane.term.display_cursor();
            if *is_cursor_line
                && is_active
                && display.visible
                && pane.term.scroll_offset == 0
                && !overlays_open
            {
                // Paint the cursor that matches the displayed cells (the
                // snapshot cursor while a ?2026 snapshot is on screen).
                // Using the live parser cursor here put the bar mid-text
                // while TUIs over SSH redrew their screen.
                let cursor_col =
                    display.col.min(cols.saturating_sub(1));
                let target_col = cursor_col as f32;
                let target_row = display.row as f32;
                if !pane.cursor_anim_initialized {
                    pane.cursor_anim_col = target_col;
                    pane.cursor_anim_row = target_row;
                    pane.cursor_anim_initialized = true;
                } else if !pane.cursor_smooth_next {
                    // Navigation from a resting cursor (arrow keys, home/end,
                    // etc.): snap exactly to the cell. Smoothing these made
                    // the bar lag between letters and come to rest floating
                    // mid-glyph instead of on the character. Typing (or a
                    // navigation key pressed mid-glide) keeps
                    // `cursor_smooth_next` set, so the glide continues in the
                    // smoothing branch below and still settles exactly.
                    pane.cursor_anim_col = target_col;
                    pane.cursor_anim_row = target_row;
                } else {
                    // The glide flag is set on the keypress, before the
                    // PTY echo moves the cursor; only consume it once an
                    // actual move has happened and settled.
                    let was_off_target = pane.cursor_anim_col != target_col
                        || pane.cursor_anim_row != target_row;
                    // Long jumps (SSH echo bursts, TUI redraws that
                    // reposition the cursor across the screen) must not
                    // sweep the bar across the text: large moves snap, only
                    // the short single-cell steps of normal typing glide.
                    let jump_cells = (target_col - pane.cursor_anim_col).abs()
                        + (target_row - pane.cursor_anim_row).abs() * 2.0;
                    if jump_cells > 4.0 {
                        pane.cursor_anim_col = target_col;
                        pane.cursor_anim_row = target_row;
                        pane.cursor_smooth_next = false;
                    } else {
                        let dt = ui.input(|i| i.stable_dt).clamp(0.0, 0.05);
                        // Exponential smoothing for larger jumps (click to
                        // position, programmatic cursor moves).
                        let speed = 34.0_f32;
                        let t = 1.0 - (-speed * dt).exp();
                        pane.cursor_anim_col += (target_col - pane.cursor_anim_col) * t;
                        pane.cursor_anim_row += (target_row - pane.cursor_anim_row) * t;

                        // Snap when very close to avoid endless tiny repaints.
                        if (target_col - pane.cursor_anim_col).abs() < 0.02 {
                            pane.cursor_anim_col = target_col;
                        }
                        if (target_row - pane.cursor_anim_row).abs() < 0.02 {
                            pane.cursor_anim_row = target_row;
                        }
                        let animating = (target_col - pane.cursor_anim_col).abs() >= 0.02
                            || (target_row - pane.cursor_anim_row).abs() >= 0.02;
                        if !animating && was_off_target {
                            // Settled after a real move: the next single-step
                            // move snaps again unless it comes from typing.
                            pane.cursor_smooth_next = false;
                        }
                        if animating {
                            // Time-based wake-ups (like the PTY path below)
                            // instead of immediate repaints, so the glide
                            // always runs to completion at ~60 FPS even
                            // while the terminal is otherwise idle.
                            ui.ctx()
                                .request_repaint_after(std::time::Duration::from_millis(16));
                        }
                    }
                }

                let cx = origin.x + pane.cursor_anim_col * cell_w;
                let cy = origin.y + pane.cursor_anim_row * cell_h;
                let cursor_rect =
                    egui::Rect::from_min_size(egui::pos2(cx, cy), egui::vec2(cell_w, cell_h));
                let cursor_color = to_color32(theme.cursor);
                let cursor_rgba = Color32::from_rgba_unmultiplied(
                    cursor_color.r(),
                    cursor_color.g(),
                    cursor_color.b(),
                    190,
                );
                let mut draw_block = true;
                match cursor_style.as_str() {
                    "bar" => {
                        draw_block = false;
                        // A thin, crisp bar reads better than a block,
                        // especially on high-DPI macOS screens.
                        let w = 2.0_f32;
                        // Offset the bar cursor slightly to the right for better visual alignment with text
                        let bar_offset = 1.0_f32;
                        let rect = egui::Rect::from_min_size(
                            egui::pos2(cx + bar_offset, cy),
                            egui::vec2(w, cell_h),
                        );
                        if window_focused {
                            painter.rect_filled(rect, 1.0, cursor_rgba);
                        } else {
                            painter.rect_stroke(
                                rect,
                                1.0,
                                Stroke::new(1.5_f32, cursor_color),
                                egui::StrokeKind::Inside,
                            );
                        }
                    }
                    "underline" => {
                        draw_block = false;
                        let h = (cell_h * 0.10).max(1.5);
                        let rect = egui::Rect::from_min_size(
                            egui::pos2(cx, cy + cell_h - h),
                            egui::vec2(cell_w, h),
                        );
                        if window_focused {
                            painter.rect_filled(rect, 1.0, cursor_rgba);
                        } else {
                            painter.rect_stroke(
                                rect,
                                1.0,
                                Stroke::new(1.5_f32, cursor_color),
                                egui::StrokeKind::Inside,
                            );
                        }
                    }
                    _ => {
                        if window_focused {
                            painter.rect_filled(cursor_rect, 2.0, cursor_rgba);
                        } else {
                            draw_block = false;
                            painter.rect_stroke(
                                cursor_rect,
                                2.0,
                                Stroke::new(1.5_f32, cursor_color),
                                egui::StrokeKind::Inside,
                            );
                        }
                    }
                }
                if draw_block {
                    if let Some(cell) = line.get(cursor_col) {
                        if cell.c != ' ' {
                            let mut text_buf = String::new();
                            cell.push_text(&mut text_buf);
                            let galley =
                                painter.layout_no_wrap(text_buf, font_id.clone(), bg);
                            painter.galley(egui::pos2(cx, cy), galley, bg);
                        }
                    }
                }

                // Ghost suggestion: only if nothing was painted there already.
                // It starts AT the cursor cell (the insertion point), not
                // one cell past it — the old +1 left a phantom blank cell
                // before the suggested text.
                if let Some(sug) = pane.suggestion.clone() {
                    let chars = sug.chars().count();
                    let overlap = ghost_overlaps_text(line, cursor_col, chars);
                    if !overlap {
                        let x = origin.x + cursor_col as f32 * cell_w;
                        let galley =
                            painter.layout_no_wrap(sug, font_id.clone(), SUGGESTION);
                        painter.galley(egui::pos2(x, cy), galley, SUGGESTION);
                    }
                }
            }
        }

        // Context menu (only when the app isn't consuming the mouse)
        if !mouse_reporting {
            let mut ctx_copy = false;
            let mut ctx_paste = false;
            let mut ctx_select_all = false;
            let mut ctx_clear_selection = false;
            let mut ctx_clear_terminal = false;
            pane_resp.context_menu(|ui| {
                ui.set_min_width(180.0);
                if multiple_panes && ui.button("Cerrar panel").clicked() {
                    out.close = true;
                    ui.close_menu();
                }
                if multiple_panes {
                    ui.separator();
                }
                if ui.button("Copiar        (Ctrl+Shift+C)").clicked() {
                    ctx_copy = true;
                    ui.close_menu();
                }
                if ui.button("Pegar         (Ctrl+Shift+V)").clicked() {
                    ctx_paste = true;
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("Seleccionar todo").clicked() {
                    ctx_select_all = true;
                    ui.close_menu();
                }
                if ui.button("Limpiar selección").clicked() {
                    ctx_clear_selection = true;
                    ui.close_menu();
                }
                if ui.button("Limpiar").clicked() {
                    ctx_clear_terminal = true;
                    ui.close_menu();
                }
            });
            if ctx_copy {
                let text = match (pane.sel_start, pane.sel_end) {
                    (Some(s), Some(e)) if s != e => selected_text(&pane.term, s, e),
                    _ => String::new(),
                };
                if text.trim().is_empty() {
                    out.status = Some("Nada seleccionado para copiar".to_string());
                } else {
                    out.copy_text = Some(text);
                }
            }
            if ctx_paste {
                if let Some(text) = read_clipboard_text() {
                    pane.term.scroll_view_to_bottom();
                    pane.sel_start = None;
                    pane.sel_end = None;
                    let ok = if pane.term.bracketed_paste && text.contains('\n') {
                        let mut buf = Vec::new();
                        buf.extend_from_slice(b"\x1b[200~");
                        buf.extend_from_slice(text.as_bytes());
                        buf.extend_from_slice(b"\x1b[201~");
                        pane.pty.write(&buf).is_ok()
                    } else {
                        pane.pty.write(text.as_bytes()).is_ok()
                    };
                    out.status = Some(if ok {
                        "Texto pegado".to_string()
                    } else {
                        "No se pudo pegar".to_string()
                    });
                } else {
                    out.status =
                        Some("No se pudo leer el portapapeles (usa Ctrl+Shift+V)".to_string());
                }
            }
            if ctx_select_all {
                let last_row = pane.term.rows.saturating_sub(1);
                let last_col = pane.term.cols.saturating_sub(1);
                pane.sel_start = Some(CellPos { row: 0, col: 0 });
                pane.sel_end = Some(CellPos {
                    row: last_row,
                    col: last_col,
                });
            }
            if ctx_clear_selection {
                pane.sel_start = None;
                pane.sel_end = None;
            }
            if ctx_clear_terminal {
                pane.sel_start = None;
                pane.sel_end = None;
                if pane.term.alt_screen.is_none() {
                    if pane.line.trim().is_empty() {
                        let _ = pane.pty.write(b"clear\r");
                    } else {
                        let _ = pane.pty.write(b"\x15clear\r");
                        pane.line.clear();
                        pane.suggestion = None;
                    }
                } else {
                    let _ = pane.pty.write(b"\x0c");
                }
            }
        }

        out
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
