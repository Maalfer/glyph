use crate::pty::PtyHandle;
use crate::terminal::{Terminal, Theme};
use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, FontId, Key, Modifiers, RichText, Stroke};

#[derive(Clone, Copy, PartialEq, Eq)]
enum SettingsTab {
    Temas,
    Apariencia,
    Ayuda,
}

pub struct GlyphApp {
    term: Terminal,
    pty: PtyHandle,
    font_size: f32,
    cell_w: f32,
    cell_h: f32,
    last_cols: usize,
    last_rows: usize,
    window_title: String,
    show_settings: bool,
    settings_tab: SettingsTab,
    theme: Theme,
    themes: Vec<Theme>,
    status_message: Option<String>,
}

impl GlyphApp {
    pub fn new(cc: &eframe::CreationContext<'_>, pty: PtyHandle, cols: usize, rows: usize) -> Self {
        let theme = Theme::nord();
        setup_fonts(&cc.egui_ctx);
        setup_style(&cc.egui_ctx, &theme);
        let mut term = Terminal::new(cols, rows);
        term.apply_theme(&theme);
        Self {
            term,
            pty,
            font_size: 14.0,
            cell_w: 0.0,
            cell_h: 0.0,
            last_cols: cols,
            last_rows: rows,
            window_title: "Glyph Terminal".to_string(),
            show_settings: false,
            settings_tab: SettingsTab::Temas,
            theme,
            themes: Theme::presets(),
            status_message: None,
        }
    }

    fn measure_cell(&mut self, ui: &egui::Ui) {
        let font_id = FontId::monospace(self.font_size);
        let galley = ui.painter().layout_no_wrap("M".to_string(), font_id.clone(), Color32::WHITE);
        self.cell_w = galley.rect.width().max(1.0);
        self.cell_h = (galley.rect.height() + 2.0).max(1.0);
    }

    fn handle_input(&mut self, ctx: &egui::Context) {
        if self.show_settings {
            // Don't send keys to terminal while settings modal is open (except Escape to close is handled by UI)
            // Still consume paste/copy? no.
            return;
        }

        let events = ctx.input(|i| i.events.clone());
        let mut text_to_send: Vec<u8> = Vec::new();
        let mut paste_text: Option<String> = None;

        for ev in events {
            match ev {
                egui::Event::Text(t) => {
                    if t.is_empty() { continue; }
                    if t.chars().all(|c| c.is_control()) { continue; }
                    if t.len() == 1 {
                        let b = t.as_bytes()[0];
                        if b < 0x20 { continue; }
                    }
                    if self.term.bracketed_paste && t.contains('\n') {
                        text_to_send.extend_from_slice(b"\x1b[200~");
                        text_to_send.extend_from_slice(t.as_bytes());
                        text_to_send.extend_from_slice(b"\x1b[201~");
                    } else {
                        text_to_send.extend_from_slice(t.as_bytes());
                    }
                }
                egui::Event::Key { key, pressed: true, modifiers, .. } => {
                    if modifiers.ctrl && modifiers.shift && (key == Key::C || key == Key::V) {
                        continue;
                    }
                    let is_ctrl_combo = modifiers.ctrl && !modifiers.shift;
                    let is_alt_combo = modifiers.alt;
                    let is_special = matches!(key,
                        Key::Enter | Key::Backspace | Key::Tab | Key::Escape |
                        Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight |
                        Key::Home | Key::End | Key::Insert | Key::Delete | Key::PageUp | Key::PageDown |
                        Key::F1|Key::F2|Key::F3|Key::F4|Key::F5|Key::F6|Key::F7|Key::F8|Key::F9|Key::F10|Key::F11|Key::F12
                    );
                    if is_ctrl_combo || is_alt_combo || is_special {
                        if let Some(bytes) = key_to_bytes(key, modifiers, self.term.application_cursor) {
                            text_to_send.extend_from_slice(&bytes);
                        }
                    }
                }
                egui::Event::Paste(text) => {
                    paste_text = Some(text);
                }
                _ => {}
            }
        }

        let copy_pressed = ctx.input(|i| i.modifiers.ctrl && i.modifiers.shift && i.key_pressed(Key::C));
        if copy_pressed {
            let text = screen_to_text(&self.term);
            ctx.copy_text(text);
            self.status_message = Some("Contenido copiado".to_string());
        }

        if let Some(text) = paste_text {
            if self.term.bracketed_paste {
                let mut buf = Vec::new();
                buf.extend_from_slice(b"\x1b[200~");
                buf.extend_from_slice(text.as_bytes());
                buf.extend_from_slice(b"\x1b[201~");
                let _ = self.pty.write(&buf);
            } else {
                let _ = self.pty.write(text.as_bytes());
            }
        }

        if !text_to_send.is_empty() {
            self.term.scroll_view_to_bottom();
            let _ = self.pty.write(&text_to_send);
        }
    }

    fn drain_pty(&mut self) -> bool {
        let mut got = false;
        loop {
            match self.pty.rx.try_recv() {
                Ok(chunk) => {
                    self.term.advance_bytes(&chunk);
                    got = true;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => return false,
            }
        }
        if got {
            if !self.term.responses.is_empty() {
                let responses = std::mem::take(&mut self.term.responses);
                for r in responses {
                    let _ = self.pty.write(&r);
                }
            }
            self.window_title = self.term.title.clone();
        }
        true
    }

    fn apply_theme(&mut self, theme: Theme, ctx: &egui::Context) {
        self.theme = theme.clone();
        self.term.apply_theme(&theme);
        setup_style(ctx, &theme);
        self.status_message = Some(format!("Tema aplicado: {}", self.theme.name));
    }

    fn render_settings_modal(&mut self, ctx: &egui::Context) {
        if !self.show_settings { return; }

        let mut open = self.show_settings;
        let panel_color = to_color32(self.theme.panel);
        let bg_color = to_color32(self.theme.bg);
        let accent = to_color32(self.theme.accent);
        let fg = to_color32(self.theme.fg);

        egui::Window::new("⚙ Ajustes")
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .default_width(560.0)
            .frame(egui::Frame::window(&ctx.style()).fill(bg_color).stroke(Stroke::new(1.0_f32, Color32::from_rgb(0x3a, 0x40, 0x4c))))
            .show(ctx, |ui| {
                ui.set_min_height(320.0);
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.settings_tab, SettingsTab::Temas, RichText::new("🎨 Temas").color(fg));
                    ui.selectable_value(&mut self.settings_tab, SettingsTab::Apariencia, RichText::new("🔧 Apariencia").color(fg));
                    ui.selectable_value(&mut self.settings_tab, SettingsTab::Ayuda, RichText::new("❓ Ayuda").color(fg));
                });
                ui.add_space(8.0);
                ui.separator();
                ui.add_space(8.0);

                match self.settings_tab {
                    SettingsTab::Temas => {
                        ui.label(RichText::new("Selecciona un tema").color(accent).strong());
                        ui.add_space(8.0);
                        let themes = self.themes.clone();
                        egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                            for theme in themes.iter() {
                                let selected = self.theme.name == theme.name;
                                let mut frame = egui::Frame::group(ui.style()).fill(panel_color).inner_margin(egui::Margin::same(10));
                                if selected {
                                    frame = frame.stroke(Stroke::new(1.0_f32, accent));
                                } else {
                                    frame = frame.stroke(Stroke::new(1.0_f32, Color32::from_rgb(0x3a, 0x40, 0x4c)));
                                }
                                frame.show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        // Color preview
                                        let (rect, _) = ui.allocate_exact_size(egui::vec2(54.0, 28.0), egui::Sense::hover());
                                        ui.painter().rect_filled(rect, 4.0, to_color32(theme.bg));
                                        ui.painter().rect_filled(
                                            egui::Rect::from_min_size(rect.min + egui::vec2(6.0, 7.0), egui::vec2(14.0, 4.0)),
                                            1.0,
                                            to_color32(theme.accent),
                                        );
                                        ui.painter().rect_filled(
                                            egui::Rect::from_min_size(rect.min + egui::vec2(6.0, 15.0), egui::vec2(22.0, 4.0)),
                                            1.0,
                                            to_color32(theme.fg),
                                        );
                                        ui.painter().rect_stroke(rect, 4.0, Stroke::new(1.0_f32, Color32::from_rgb(0x55, 0x55, 0x55)), egui::StrokeKind::Inside);

                                        ui.vertical(|ui| {
                                            ui.label(RichText::new(&theme.name).color(fg).strong());
                                            let desc = match theme.name.as_str() {
                                                "Nord" => "Oscuro, frío y suave (por defecto)",
                                                "Dracula" => "Oscuro con acentos vibrantes",
                                                "Monokai" => "Contraste cálido clásico",
                                                "Solarized Dark" => "Paleta Solarized para sesiones largas",
                                                "Claro" => "Tema claro para entornos iluminados",
                                                _ => "Tema personalizado",
                                            };
                                            ui.label(RichText::new(desc).color(Color32::from_rgb(0x9a, 0xa5, 0xb1)).size(12.0));
                                        });

                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            let btn_text = if selected { "Activo" } else { "Aplicar" };
                                            if ui.add_enabled(!selected, egui::Button::new(btn_text)).clicked() {
                                                let t = theme.clone();
                                                self.apply_theme(t, ctx);
                                            }
                                        });
                                    });
                                });
                                ui.add_space(6.0);
                            }
                        });
                    }
                    SettingsTab::Apariencia => {
                        ui.label(RichText::new("Apariencia").color(accent).strong());
                        ui.add_space(10.0);

                        ui.group(|ui| {
                            ui.label(RichText::new("Tamaño de fuente").color(fg));
                            ui.horizontal(|ui| {
                                if ui.button("A-").clicked() {
                                    self.font_size = (self.font_size - 1.0).max(9.0);
                                    self.status_message = Some(format!("Fuente: {} px", self.font_size as i32));
                                }
                                ui.label(RichText::new(format!("{:.0} px", self.font_size)).color(accent).strong());
                                if ui.button("A+").clicked() {
                                    self.font_size = (self.font_size + 1.0).min(28.0);
                                    self.status_message = Some(format!("Fuente: {} px", self.font_size as i32));
                                }
                                if ui.button("Restablecer").clicked() {
                                    self.font_size = 14.0;
                                }
                            });
                        });

                        ui.add_space(8.0);
                        ui.group(|ui| {
                            ui.label(RichText::new("Scrollback").color(fg));
                            ui.label(RichText::new(format!("Líneas máximas en historial: {}", self.term.max_scrollback)).color(Color32::from_rgb(0x9a, 0xa5, 0xb1)));
                            ui.horizontal(|ui| {
                                if ui.button("2000").clicked() { self.term.max_scrollback = 2000; }
                                if ui.button("5000").clicked() { self.term.max_scrollback = 5000; }
                                if ui.button("10000").clicked() { self.term.max_scrollback = 10000; }
                            });
                        });

                        ui.add_space(8.0);
                        ui.group(|ui| {
                            ui.label(RichText::new("Info de sesión").color(fg));
                            ui.label(RichText::new(format!("Terminal: {}x{}", self.term.cols, self.term.rows)).color(Color32::from_rgb(0x9a, 0xa5, 0xb1)));
                            ui.label(RichText::new(format!("Shell: {}", std::env::var("SHELL").unwrap_or_else(|_| "/bin/bash".to_string()))).color(Color32::from_rgb(0x9a, 0xa5, 0xb1)));
                            ui.label(RichText::new("TERM: xterm-256color").color(Color32::from_rgb(0x9a, 0xa5, 0xb1)));
                        });
                    }
                    SettingsTab::Ayuda => {
                        ui.label(RichText::new("Ayuda rápida").color(accent).strong());
                        ui.add_space(8.0);
                        egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                            ui.group(|ui| {
                                ui.label(RichText::new("Atajos").color(fg).strong());
                                let items = [
                                    ("Ctrl+Shift+C", "Copiar contenido de la sesión"),
                                    ("Ctrl+Shift+V", "Pegar"),
                                    ("Rueda del ratón", "Desplazarse por el historial (scrollback)"),
                                    ("Ctrl+C", "Interrumpir proceso actual (SIGINT)"),
                                    ("Ctrl+D", "EOF / salir del shell"),
                                    ("Ctrl+L", "Limpiar pantalla (si el shell lo soporta)"),
                                    ("Tab", "Autocompletar en shell"),
                                ];
                                for (k, v) in items {
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(k).color(accent).monospace());
                                        ui.label(RichText::new("-").color(Color32::from_rgb(0x7a, 0x85, 0x91)));
                                        ui.label(RichText::new(v).color(Color32::from_rgb(0xb8, 0xc2, 0xcc)));
                                    });
                                }
                            });
                            ui.add_space(8.0);
                            ui.group(|ui| {
                                ui.label(RichText::new("Acerca de Glyph").color(fg).strong());
                                ui.label(RichText::new("Glyph Terminal es una terminal moderna estilo Warp escrita en Rust.").color(Color32::from_rgb(0xb8, 0xc2, 0xcc)));
                                ui.label(RichText::new("MVP: emulación VT real por PTY, temas, scrollback y UI moderna.").color(Color32::from_rgb(0xb8, 0xc2, 0xcc)));
                                ui.add_space(4.0);
                                ui.label(RichText::new("Tip: abre Ajustes (⚙) para cambiar tema y tamaño de fuente.").color(Color32::from_rgb(0x9a, 0xa5, 0xb1)).italics());
                            });
                        });
                    }
                }

                ui.add_space(10.0);
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("Glyph Terminal v{}", env!("CARGO_PKG_VERSION"))).color(Color32::from_rgb(0x7a, 0x85, 0x91)).size(11.0));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Cerrar").clicked() {
                            self.show_settings = false;
                        }
                    });
                });
            });

        self.show_settings = open;
    }
}

impl eframe::App for GlyphApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let alive = self.drain_pty();
        if !alive {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        self.handle_input(ctx);

        let panel = to_color32(self.theme.panel);
        let bg = to_color32(self.theme.bg);
        let fg = to_color32(self.theme.fg);
        let accent = to_color32(self.theme.accent);
        let muted = Color32::from_rgb(0x8a, 0x93, 0x9e);

        // Top bar
        egui::TopBottomPanel::top("top_bar")
            .exact_height(38.0)
            .frame(egui::Frame::NONE.fill(panel).inner_margin(egui::Margin::symmetric(12, 0)))
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(RichText::new("⬡ GLYPH").color(accent).strong().size(13.0));
                    ui.add_space(12.0);
                    ui.label(RichText::new(&self.window_title).color(muted).size(12.0));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let settings_btn = ui.add(
                            egui::Button::new(RichText::new("⚙ Ajustes").color(fg).size(12.0))
                                .fill(Color32::from_rgb(0x2a, 0x30, 0x3a))
                                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(0x45, 0x4d, 0x58)))
                        );
                        if settings_btn.clicked() {
                            self.show_settings = !self.show_settings;
                        }

                    });
                });
            });

        // Bottom status bar
        egui::TopBottomPanel::bottom("status_bar")
            .exact_height(24.0)
            .frame(egui::Frame::NONE.fill(panel).inner_margin(egui::Margin::symmetric(12, 0)))
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let mode = if self.term.alt_screen.is_some() { "APP" } else { "SHELL" };
                    ui.label(RichText::new(mode).color(Color32::from_rgb(0xa3, 0xbe, 0x8c)).size(11.0));
                    ui.add_space(10.0);
                    ui.label(RichText::new(format!("{}x{}", self.term.cols, self.term.rows)).color(muted).size(11.0));
                    ui.add_space(10.0);
                    ui.label(RichText::new(format!("Tema: {}", self.theme.name)).color(muted).size(11.0));
                    if self.term.scroll_offset > 0 {
                        ui.add_space(10.0);
                        ui.label(RichText::new(format!("scroll: -{}", self.term.scroll_offset)).color(Color32::from_rgb(0xeb, 0xcb, 0x8b)).size(11.0));
                    }
                    if let Some(msg) = &self.status_message {
                        ui.add_space(10.0);
                        ui.label(RichText::new(msg).color(accent).size(11.0));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(format!("Glyph Terminal v{}", env!("CARGO_PKG_VERSION"))).color(muted).size(11.0));
                    });
                });
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(bg).inner_margin(egui::Margin::same(8)))
            .show(ctx, |ui| {
                self.measure_cell(ui);

                let avail = ui.available_size();
                let cols = ((avail.x / self.cell_w).floor() as usize).max(10);
                let rows = ((avail.y / self.cell_h).floor() as usize).max(4);
                if cols != self.last_cols || rows != self.last_rows {
                    self.last_cols = cols;
                    self.last_rows = rows;
                    self.term.resize(cols, rows);
                    let _ = self.pty.resize(cols as u16, rows as u16);
                }

                let scroll_delta = ui.input(|i| i.raw_scroll_delta.y);
                if scroll_delta > 0.0 {
                    let lines = ((scroll_delta / self.cell_h).ceil() as usize).max(1);
                    self.term.scroll_view_up(lines * 3);
                } else if scroll_delta < 0.0 {
                    let lines = (((-scroll_delta) / self.cell_h).ceil() as usize).max(1);
                    self.term.scroll_view_down(lines * 3);
                }

                let (response, painter) = ui.allocate_painter(avail, egui::Sense::click());
                let origin = response.rect.min;
                painter.rect_filled(response.rect, 0.0, bg);

                if response.clicked() {
                    ui.memory_mut(|m| m.request_focus(response.id));
                }
                ui.memory_mut(|m| m.request_focus(response.id));

                let lines = self.term.visible_lines();
                let font_id = FontId::monospace(self.font_size);

                for (row_idx, (line, is_cursor_line)) in lines.iter().enumerate() {
                    let y = origin.y + row_idx as f32 * self.cell_h;

                    // Background runs
                    let mut col = 0usize;
                    while col < line.len() {
                        let bgc = line[col].effective_bg();
                        let start = col;
                        while col < line.len() && line[col].effective_bg() == bgc { col += 1; }
                        if bgc != self.theme.bg {
                            let x0 = origin.x + start as f32 * self.cell_w;
                            let x1 = origin.x + col as f32 * self.cell_w;
                            painter.rect_filled(
                                egui::Rect::from_min_max(egui::pos2(x0, y), egui::pos2(x1, y + self.cell_h)),
                                0.0,
                                to_color32(bgc),
                            );
                        }
                    }

                    // Text
                    let mut col = 0usize;
                    while col < line.len() {
                        let cell = &line[col];
                        let ch = cell.c;
                        if ch != ' ' {
                            let color = to_color32(cell.effective_fg());
                            let mut job = egui::text::LayoutJob::default();
                            let mut fmt = egui::TextFormat::default();
                            fmt.font_id = font_id.clone();
                            fmt.color = color;
                            fmt.italics = cell.italic;
                            fmt.underline = if cell.underline { Stroke::new(1.0_f32, color) } else { Stroke::NONE };
                            job.append(&ch.to_string(), 0.0, fmt);
                            let galley = painter.layout_job(job);
                            let x = origin.x + col as f32 * self.cell_w;
                            painter.galley(egui::pos2(x, y), galley, color);
                        }
                        col += 1;
                    }

                    // Cursor
                    if *is_cursor_line && self.term.cursor.visible && self.term.scroll_offset == 0 && !self.show_settings {
                        let cx = origin.x + self.term.cursor.col.min(self.term.cols.saturating_sub(1)) as f32 * self.cell_w;
                        let cy = origin.y + self.term.cursor.row as f32 * self.cell_h;
                        let cursor_rect = egui::Rect::from_min_size(egui::pos2(cx, cy), egui::vec2(self.cell_w, self.cell_h));
                        let cursor_color = to_color32(self.theme.cursor);
                        painter.rect_filled(cursor_rect, 1.0, Color32::from_rgba_unmultiplied(cursor_color.r(), cursor_color.g(), cursor_color.b(), 180));
                        if let Some(cell) = line.get(self.term.cursor.col) {
                            let ch = if cell.c == ' ' { ' ' } else { cell.c };
                            if ch != ' ' {
                                let galley = painter.layout_no_wrap(ch.to_string(), font_id.clone(), bg);
                                painter.galley(egui::pos2(cx, cy), galley, bg);
                            }
                        }
                    }
                }

                let top = response.rect.top();
                painter.line_segment(
                    [egui::pos2(response.rect.left(), top), egui::pos2(response.rect.right(), top)],
                    Stroke::new(1.0_f32, Color32::from_rgb(0x2a, 0x2f, 0x3a)),
                );
            });

        // Settings modal on top
        self.render_settings_modal(ctx);

        // Clear transient status message after some time? (simple: keep until next action)
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }
}

fn to_color32(c: crate::terminal::Color) -> Color32 {
    Color32::from_rgb(c.r, c.g, c.b)
}

fn screen_to_text(term: &Terminal) -> String {
    let mut out = String::new();
    for line in term.scrollback.iter() {
        let mut s: String = line.iter().map(|c| c.c).collect();
        while s.ends_with(' ') { s.pop(); }
        out.push_str(&s);
        out.push('\n');
    }
    for line in term.screen.iter() {
        let mut s: String = line.iter().map(|c| c.c).collect();
        while s.ends_with(' ') { s.pop(); }
        out.push_str(&s);
        out.push('\n');
    }
    out
}

fn key_to_bytes(key: Key, modifiers: Modifiers, app_cursor: bool) -> Option<Vec<u8>> {
    if modifiers.ctrl && modifiers.shift && (key == Key::C || key == Key::V) {
        return None;
    }
    if modifiers.ctrl && !modifiers.alt {
        let byte = match key {
            Key::A => Some(0x01),
            Key::B => Some(0x02),
            Key::C => Some(0x03),
            Key::D => Some(0x04),
            Key::E => Some(0x05),
            Key::F => Some(0x06),
            Key::G => Some(0x07),
            Key::H => Some(0x08),
            Key::I => Some(0x09),
            Key::J => Some(0x0a),
            Key::K => Some(0x0b),
            Key::L => Some(0x0c),
            Key::M => Some(0x0d),
            Key::N => Some(0x0e),
            Key::O => Some(0x0f),
            Key::P => Some(0x10),
            Key::Q => Some(0x11),
            Key::R => Some(0x12),
            Key::S => Some(0x13),
            Key::T => Some(0x14),
            Key::U => Some(0x15),
            Key::V => Some(0x16),
            Key::W => Some(0x17),
            Key::X => Some(0x18),
            Key::Y => Some(0x19),
            Key::Z => Some(0x1a),
            Key::OpenBracket => Some(0x1b),
            Key::Backslash => Some(0x1c),
            Key::CloseBracket => Some(0x1d),
            Key::Space => Some(0x00),
            _ => None,
        };
        if let Some(b) = byte {
            return Some(vec![b]);
        }
    }

    let seq: Option<&[u8]> = match key {
        Key::Enter => Some(b"\r"),
        Key::Backspace => Some(&[0x7f]),
        Key::Tab => {
            if modifiers.shift { Some(b"\x1b[Z") } else { Some(b"\t") }
        }
        Key::Escape => Some(&[0x1b]),
        Key::ArrowUp => Some(if app_cursor { b"\x1bOA" } else { b"\x1b[A" }),
        Key::ArrowDown => Some(if app_cursor { b"\x1bOB" } else { b"\x1b[B" }),
        Key::ArrowRight => Some(if app_cursor { b"\x1bOC" } else { b"\x1b[C" }),
        Key::ArrowLeft => Some(if app_cursor { b"\x1bOD" } else { b"\x1b[D" }),
        Key::Home => Some(if app_cursor { b"\x1bOH" } else { b"\x1b[H" }),
        Key::End => Some(if app_cursor { b"\x1bOF" } else { b"\x1b[F" }),
        Key::Insert => Some(b"\x1b[2~"),
        Key::Delete => Some(b"\x1b[3~"),
        Key::PageUp => Some(b"\x1b[5~"),
        Key::PageDown => Some(b"\x1b[6~"),
        Key::F1 => Some(b"\x1bOP"),
        Key::F2 => Some(b"\x1bOQ"),
        Key::F3 => Some(b"\x1bOR"),
        Key::F4 => Some(b"\x1bOS"),
        Key::F5 => Some(b"\x1b[15~"),
        Key::F6 => Some(b"\x1b[17~"),
        Key::F7 => Some(b"\x1b[18~"),
        Key::F8 => Some(b"\x1b[19~"),
        Key::F9 => Some(b"\x1b[20~"),
        Key::F10 => Some(b"\x1b[21~"),
        Key::F11 => Some(b"\x1b[23~"),
        Key::F12 => Some(b"\x1b[24~"),
        _ => None,
    };

    seq.map(|s| s.to_vec())
}

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let candidates = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
        "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
        "/usr/share/fonts/liberation-mono/LiberationMono-Regular.ttf",
        "/usr/share/fonts/truetype/ubuntu/UbuntuMono-R.ttf",
        "/usr/share/fonts/noto/NotoSansMono-Regular.ttf",
        "/usr/share/fonts/truetype/noto/NotoSansMono-Regular.ttf",
    ];
    for path in candidates {
        if let Ok(data) = std::fs::read(path) {
            fonts.font_data.insert("mono".to_owned(), std::sync::Arc::new(FontData::from_owned(data)));
            fonts.families.get_mut(&FontFamily::Monospace).unwrap().insert(0, "mono".to_owned());
            fonts.families.get_mut(&FontFamily::Proportional).unwrap().insert(0, "mono".to_owned());
            break;
        }
    }
    ctx.set_fonts(fonts);
}

fn setup_style(ctx: &egui::Context, theme: &Theme) {
    let mut style = (*ctx.style()).clone();
    let is_light = theme.name == "Claro";
    style.visuals = if is_light { egui::Visuals::light() } else { egui::Visuals::dark() };
    style.visuals.panel_fill = to_color32(theme.panel);
    style.visuals.window_fill = to_color32(theme.bg);
    style.visuals.extreme_bg_color = to_color32(theme.panel);
    style.visuals.widgets.noninteractive.fg_stroke.color = to_color32(theme.fg);
    style.visuals.widgets.inactive.fg_stroke.color = to_color32(theme.fg);
    style.visuals.override_text_color = Some(to_color32(theme.fg));
    ctx.set_style(style);
}
