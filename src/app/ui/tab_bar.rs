//! The custom tab bar: tabs, drag-to-reorder, the "+" button, the settings
//! gear and (on Linux/Windows) the integrated window controls.

#[cfg(target_os = "macos")]
use crate::app::tabbar::TRAFFIC_LIGHTS_INSET;
#[cfg(not(target_os = "macos"))]
use crate::app::tabbar::{window_control_button, WindowControl};
use crate::app::style::{blend_color, hover_overlay, to_color32};
use crate::app::tabbar::{compute_tab_visuals, TAB_BAR_HEIGHT};
use crate::app::GlyphApp;
use crate::i18n::{tr, tr_with, Msg};
use crate::icons::{self, Icon};
use crate::shortcuts::Action;
use eframe::egui::{self, Color32, FontId, Stroke};

impl GlyphApp {
    pub(in crate::app) fn render_tab_bar(&mut self, ctx: &egui::Context) {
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
                                    .on_hover_text(tr(if self.tabs.len() == 1 {
                                        Msg::CloseTerminalHover
                                    } else {
                                        Msg::CloseTabHover
                                    }));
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
                                    if ui.button(tr(Msg::MenuRenameTab)).clicked() {
                                        menu_rename = true;
                                        ui.close_menu();
                                    }
                                    ui.separator();
                                    if ui.button(tr(Msg::MenuSplitSide)).clicked() {
                                        menu_split_cols = true;
                                        ui.close_menu();
                                    }
                                    if ui.button(tr(Msg::MenuSplitTopBottom)).clicked() {
                                        menu_split_rows = true;
                                        ui.close_menu();
                                    }
                                    if tab.color.is_some() {
                                        ui.separator();
                                        if ui.button(tr(Msg::MenuRemoveColor)).clicked() {
                                            menu_uncolor = true;
                                            ui.close_menu();
                                        }
                                    }
                                    ui.separator();
                                    if ui.button(tr(Msg::MenuCloseTab)).clicked() {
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
                                .on_hover_text(tr_with(
                                    Msg::NewTabHover,
                                    &[&self.shortcuts.binding(Action::NewTab).display()],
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
                            .on_hover_text(tr_with(
                                Msg::SettingsHover,
                                &[&self.shortcuts.binding(Action::OpenSettings).display()],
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
                        self.set_status(tr(Msg::TabColorRemoved).to_string());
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
}
