//! The settings dialog and its five pages: themes, appearance, behavior,
//! shortcuts and help.

use super::config::{cursor_style_label, CURSOR_STYLES};
use super::settings::SettingsTab;
use super::shell_integration::{
    ensure_shell_integration, prompt_colors, prompt_style_label, PROMPT_STYLES,
};
use super::settings::{
    render_prompt_preview, settings_nav_item, settings_section, styled_text_edit, SettingsColors,
    SETTINGS_CATEGORIES, SETTINGS_FOOTER_RESERVE, SETTINGS_HEADER_RESERVE, SETTINGS_MODAL_MIN_SIZE,
    SETTINGS_MODAL_SIZE, SETTINGS_SIDEBAR_WIDTH,
};
use super::style::{blend_color, to_color32};
use super::titles::theme_description;
use crate::shortcuts::{Action, Shortcuts};
use eframe::egui::{self, Color32, RichText, Stroke};

use super::GlyphApp;

impl GlyphApp {
    /// Settings dialog: fixed-size two-column layout. The category sidebar
    /// lives on the left; the right side shows the page of the selected
    /// category and scrolls when it outgrows the dialog. Keeping the dialog
    /// size constant means new settings never stretch it, and every category
    /// renders in its own method so adding sections stays cheap.
    pub(super) fn render_settings_modal(&mut self, ctx: &egui::Context) {
        if !self.show_settings {
            return;
        }
        if self.settings_tab == SettingsTab::Atajos {
            self.capture_shortcut(ctx);
        }

        let colors = SettingsColors::from_theme(&self.theme);
        // Never let the dialog exceed the window (small viewports).
        let screen = ctx.screen_rect().size();
        let modal_size = SETTINGS_MODAL_SIZE
            .min(screen - egui::vec2(40.0, 40.0))
            .max(SETTINGS_MODAL_MIN_SIZE);
        let body_height =
            (modal_size.y - SETTINGS_HEADER_RESERVE - SETTINGS_FOOTER_RESERVE).max(200.0);

        let mut header_close = false;
        let mut close = false;
        let frame = egui::Frame::popup(&ctx.style())
            .fill(colors.bg)
            .stroke(Stroke::new(1.0_f32, colors.border))
            .inner_margin(egui::Margin::same(14));
        let resp = egui::Modal::new(egui::Id::new("glyph_settings_modal"))
            .area(
                // Full size from the very first frame (no layout jump on open).
                egui::Modal::default_area(egui::Id::new("glyph_settings_modal"))
                    .default_size(modal_size),
            )
            .frame(frame)
            .backdrop_color(Color32::from_black_alpha(140))
            .show(ctx, |ui| {
                ui.set_min_size(modal_size);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Ajustes")
                            .color(colors.text)
                            .strong()
                            .size(15.0),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        header_close = Self::modal_close_button(ui, colors.muted);
                    });
                });
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    // Sidebar: one entry per category. Fixed width so the
                    // list stays readable no matter how many sections are
                    // added later.
                    ui.vertical(|ui| {
                        ui.set_width(SETTINGS_SIDEBAR_WIDTH);
                        ui.set_min_height(body_height);
                        let sidebar_rect = egui::Rect::from_min_size(
                            ui.cursor().min,
                            egui::vec2(SETTINGS_SIDEBAR_WIDTH, body_height),
                        );
                        ui.painter().rect_filled(
                            sidebar_rect,
                            4.0,
                            blend_color(colors.panel, colors.bg, 0.45),
                        );
                        for (value, icon, label) in SETTINGS_CATEGORIES {
                            settings_nav_item(
                                ui,
                                icon,
                                label,
                                self.settings_tab == value,
                                &mut self.settings_tab,
                                value,
                                &colors,
                            );
                            ui.add_space(2.0);
                        }
                    });
                    ui.separator();
                    // Content: the page of the selected category. It scrolls
                    // when its settings no longer fit the fixed dialog size.
                    // The explicit `vertical` is required: the ScrollArea
                    // inherits the horizontal layout of this row and would
                    // otherwise stack the page side-ways.
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .max_height(body_height)
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                match self.settings_tab {
                                    SettingsTab::Temas => self.settings_page_temas(ui, &colors),
                                    SettingsTab::Apariencia => {
                                        self.settings_page_apariencia(ui, &colors)
                                    }
                                    SettingsTab::Configuracion => {
                                        self.settings_page_configuracion(ui, &colors)
                                    }
                                    SettingsTab::Atajos => self.settings_page_atajos(ui, &colors),
                                    SettingsTab::Ayuda => self.settings_page_ayuda(ui, &colors),
                                }
                            });
                        });
                });

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("Glyph Terminal v{}", env!("CARGO_PKG_VERSION")))
                            .color(colors.muted)
                            .size(11.0),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Cerrar").clicked() {
                            close = true;
                        }
                    });
                });
            });
        if resp.backdrop_response.clicked() {
            close = true;
        }
        self.show_settings = !(header_close || close);
    }

    /// Settings page: theme picker.
    pub(super) fn settings_page_temas(&mut self, ui: &mut egui::Ui, c: &SettingsColors) {
        ui.label(RichText::new("Temas").color(c.accent).strong().size(14.0));
        ui.label(
            RichText::new(
                "Elige los colores de la terminal; el prompt unificado siempre usa los del tema activo.",
            )
            .color(c.muted)
            .size(11.5),
        );
        ui.add_space(10.0);
        // Index-based loop: cloning `self.themes` every frame while the
        // settings are open was a per-frame allocation for nothing. The
        // selected theme is only cloned when Aplicar is clicked.
        for index in 0..self.themes.len() {
            let selected = self.theme.name == self.themes[index].name;
            let mut apply = false;
            let mut frame = egui::Frame::group(ui.style())
                .fill(c.panel)
                .inner_margin(egui::Margin::same(10));
            frame = frame.stroke(Stroke::new(1.0_f32, if selected { c.accent } else { c.border }));
            frame.show(ui, |ui| {
                let theme = &self.themes[index];
                ui.horizontal(|ui| {
                    let (rect, _) =
                        ui.allocate_exact_size(egui::vec2(54.0, 28.0), egui::Sense::hover());
                    ui.painter().rect_filled(rect, 4.0, to_color32(theme.bg));
                    ui.painter().rect_filled(
                        egui::Rect::from_min_size(
                            rect.min + egui::vec2(6.0, 7.0),
                            egui::vec2(14.0, 4.0),
                        ),
                        1.0,
                        to_color32(theme.accent),
                    );
                    ui.painter().rect_filled(
                        egui::Rect::from_min_size(
                            rect.min + egui::vec2(6.0, 15.0),
                            egui::vec2(22.0, 4.0),
                        ),
                        1.0,
                        to_color32(theme.fg),
                    );
                    ui.painter().rect_stroke(
                        rect,
                        4.0,
                        Stroke::new(1.0_f32, c.border),
                        egui::StrokeKind::Inside,
                    );
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&theme.name).color(c.text).strong());
                        ui.label(
                            RichText::new(theme_description(&theme.name))
                                .color(c.muted)
                                .size(12.0),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let btn = if selected { "Activo" } else { "Aplicar" };
                        if ui.add_enabled(!selected, egui::Button::new(btn)).clicked() {
                            apply = true;
                        }
                    });
                });
            });
            if apply {
                let t = self.themes[index].clone();
                self.apply_theme(t, ui.ctx());
            }
            ui.add_space(6.0);
        }
    }

    /// Settings page: visual settings (font size, cursor, prompt).
    pub(super) fn settings_page_apariencia(&mut self, ui: &mut egui::Ui, c: &SettingsColors) {
        ui.label(
            RichText::new("Apariencia")
                .color(c.accent)
                .strong()
                .size(14.0),
        );
        ui.label(
            RichText::new("Fuente, cursor y prompt.")
                .color(c.muted)
                .size(11.5),
        );
        ui.add_space(10.0);

        settings_section(ui, "Tamaño de fuente", c, |ui| {
            ui.horizontal(|ui| {
                if ui.button("A-").clicked() {
                    self.font_size = (self.font_size - 1.0).max(8.0);
                    self.save_settings();
                    ui.ctx().request_repaint();
                }
                ui.label(
                    RichText::new(format!("{:.0} px", self.font_size))
                        .color(c.accent)
                        .strong(),
                );
                if ui.button("A+").clicked() {
                    self.font_size = (self.font_size + 1.0).min(32.0);
                    self.save_settings();
                    ui.ctx().request_repaint();
                }
                if ui.button("Restablecer").clicked() {
                    self.font_size = 14.0;
                    self.save_settings();
                    ui.ctx().request_repaint();
                }
            });
        });
        ui.add_space(8.0);

        settings_section(ui, "Cursor", c, |ui| {
            ui.label(
                RichText::new(
                    "Estilo del cursor en el panel activo. Se vuelve hueco cuando la ventana pierde el foco.",
                )
                .color(c.muted)
                .size(11.5),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                for style in CURSOR_STYLES {
                    let selected = self.cursor_style == *style;
                    if ui
                        .selectable_label(
                            selected,
                            RichText::new(cursor_style_label(style))
                                .color(if selected { c.accent } else { c.text }),
                        )
                        .clicked()
                    {
                        self.cursor_style = style.to_string();
                        self.save_settings();
                    }
                }
            });
        });
        ui.add_space(8.0);

        settings_section(ui, "Prompt", c, |ui| {
            ui.label(
                RichText::new(
                    "Prompt unificado de Glyph con los colores del tema activo: idéntico en macOS, Ubuntu, Pop!_OS, Kali, etc. Muestra usuario@host, ruta y rama de git, y el ❯ se vuelve rojo si el comando anterior falló. Aplica a zsh y bash en nuevas pestañas; fish mantiene el suyo.",
                )
                .color(c.muted)
                .size(11.5),
            );
            ui.add_space(4.0);
            if ui
                .checkbox(&mut self.glyph_prompt, "Usar el prompt unificado de Glyph")
                .changed()
            {
                ensure_shell_integration(&self.theme, &self.prompt_style, self.glyph_prompt);
                self.save_settings();
                self.set_status(
                    if self.glyph_prompt {
                        "Prompt unificado activado (nuevas pestañas)"
                    } else {
                        "Prompt del sistema activado (nuevas pestañas)"
                    }
                    .to_string(),
                );
            }
            if self.glyph_prompt {
                ui.add_space(6.0);
                ui.label(RichText::new("Estilo").color(c.muted));
                ui.horizontal(|ui| {
                    for style in PROMPT_STYLES {
                        let selected = self.prompt_style == style;
                        if ui
                            .selectable_label(
                                selected,
                                RichText::new(prompt_style_label(style))
                                    .color(if selected { c.accent } else { c.text }),
                            )
                            .clicked()
                        {
                            self.prompt_style = style.to_string();
                            ensure_shell_integration(&self.theme, &self.prompt_style, true);
                            self.save_settings();
                        }
                    }
                });
                ui.add_space(4.0);
                ui.label(RichText::new("Vista previa").color(c.muted));
                render_prompt_preview(ui, &self.prompt_style, &prompt_colors(&self.theme));
            }
        });
    }

    /// Settings page: behavior settings (startup dir, shell, selection,
    /// scrollback).
    pub(super) fn settings_page_configuracion(&mut self, ui: &mut egui::Ui, c: &SettingsColors) {
        ui.label(
            RichText::new("Configuración")
                .color(c.accent)
                .strong()
                .size(14.0),
        );
        ui.label(
            RichText::new("Comportamiento de la terminal: arranque, shell, selección e historial.")
                .color(c.muted)
                .size(11.5),
        );
        ui.add_space(10.0);

        settings_section(ui, "Directorio inicial", c, |ui| {
            ui.label(
                RichText::new(
                    "Ruta donde se ubicará la shell al abrir la terminal o nuevas pestañas. Vacío = carpeta de usuario.",
                )
                .color(c.muted)
                .size(11.5),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Ruta").color(c.muted));
                styled_text_edit(
                    ui,
                    &mut self.startup_dir_edit,
                    if cfg!(windows) {
                        "Opcional · ej: C:\\Users\\tu-usuario\\proyectos"
                    } else {
                        "Opcional · ej: /home/tu-usuario/proyectos"
                    },
                    300.0,
                    blend_color(c.text, c.bg, 0.7),
                );
                if ui.button("Aplicar").clicked() {
                    let p = self.startup_dir_edit.trim().to_string();
                    if p.is_empty() {
                        self.startup_dir.clear();
                        self.save_settings();
                        self.set_status("Directorio inicial: carpeta de usuario".to_string());
                    } else if std::path::Path::new(&p).is_dir() {
                        self.startup_dir = p;
                        self.save_settings();
                        self.set_status("Directorio inicial actualizado".to_string());
                    } else {
                        self.set_status("La ruta no existe o no es un directorio".to_string());
                    }
                }
                if ui.button("Restablecer").clicked() {
                    self.startup_dir.clear();
                    self.startup_dir_edit.clear();
                    self.save_settings();
                    self.set_status("Directorio inicial: carpeta de usuario".to_string());
                }
            });
        });
        ui.add_space(8.0);

        settings_section(ui, "Shell", c, |ui| {
            ui.label(
                RichText::new(
                    "Comando de shell para nuevas pestañas. Vacío = shell por defecto del sistema.",
                )
                .color(c.muted)
                .size(11.5),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Ruta").color(c.muted));
                styled_text_edit(
                    ui,
                    &mut self.shell_command_edit,
                    if cfg!(windows) {
                        "Opcional · ej: pwsh.exe"
                    } else {
                        "Opcional · ej: /usr/bin/fish"
                    },
                    300.0,
                    blend_color(c.text, c.bg, 0.7),
                );
                if ui.button("Aplicar").clicked() {
                    let p = self.shell_command_edit.trim().to_string();
                    if p.is_empty() {
                        self.shell_command.clear();
                        self.save_settings();
                        self.set_status("Shell por defecto del sistema".to_string());
                    } else if std::path::Path::new(&p).exists() {
                        self.shell_command = p;
                        self.save_settings();
                        self.set_status("Shell actualizada (se usa en nuevas pestañas)".to_string());
                    } else {
                        self.set_status("El ejecutable no existe".to_string());
                    }
                }
                if ui.button("Restablecer").clicked() {
                    self.shell_command.clear();
                    self.shell_command_edit.clear();
                    self.save_settings();
                    self.set_status("Shell por defecto del sistema".to_string());
                }
            });
        });
        ui.add_space(8.0);

        settings_section(ui, "Selección", c, |ui| {
            if ui
                .checkbox(
                    &mut self.copy_on_select,
                    "Copiar automáticamente al seleccionar",
                )
                .changed()
            {
                self.save_settings();
            }
        });
        ui.add_space(8.0);

        settings_section(ui, "Scrollback", c, |ui| {
            ui.label(
                RichText::new(
                    "Líneas de historial que conservan todos los paneles; el cambio se aplica al instante.",
                )
                .color(c.muted)
                .size(11.5),
            );
            ui.add_space(4.0);
            let current = self.active_pane().term.max_scrollback;
            ui.horizontal(|ui| {
                for n in [2000usize, 5000, 10000] {
                    let selected = current == n;
                    if ui
                        .selectable_label(
                            selected,
                            RichText::new(format!("{n}"))
                                .color(if selected { c.accent } else { c.text }),
                        )
                        .clicked()
                    {
                        for tab in &mut self.tabs {
                            for pane in &mut tab.panes {
                                pane.term.max_scrollback = n;
                            }
                        }
                        self.save_settings();
                    }
                }
                ui.label(
                    RichText::new(format!("Actual: {current} líneas"))
                        .color(c.muted)
                        .size(11.5),
                );
            });
        });
    }

    /// Settings page: keyboard shortcut editor.
    pub(super) fn settings_page_atajos(&mut self, ui: &mut egui::Ui, c: &SettingsColors) {
        ui.label(
            RichText::new("Atajos de teclado")
                .color(c.accent)
                .strong()
                .size(14.0),
        );
        ui.label(
            RichText::new(
                "Haz clic en una combinación y pulsa la nueva. Esc cancela la grabación. Los atajos se guardan al instante.",
            )
            .color(c.muted)
            .size(11.5),
        );
        if let Some(action) = self.rebinding_shortcut {
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!(
                    "Grabando «{}»: pulsa la combinación (Esc para cancelar).",
                    action.label()
                ))
                .color(c.accent)
                .size(11.5),
            );
        }
        if let Some(err) = &self.shortcut_error {
            ui.add_space(2.0);
            ui.label(
                RichText::new(err)
                    .color(Color32::from_rgb(0xe8, 0x4b, 0x4b))
                    .size(11.5),
            );
        }
        ui.add_space(8.0);
        let groups: [(&str, &[Action]); 5] = [
            (
                "Pestañas",
                &[
                    Action::NewTab,
                    Action::CloseTab,
                    Action::NextTab,
                    Action::PrevTab,
                    Action::RenameTab,
                ],
            ),
            (
                "División de paneles",
                &[
                    Action::SplitVertical,
                    Action::SplitHorizontal,
                    Action::SplitMenu,
                    Action::ClosePane,
                    Action::CloseWindow,
                ],
            ),
            (
                "Moverse entre paneles",
                &[
                    Action::FocusLeft,
                    Action::FocusRight,
                    Action::FocusUp,
                    Action::FocusDown,
                ],
            ),
            (
                "Redimensionar paneles",
                &[
                    Action::ResizeLeft,
                    Action::ResizeRight,
                    Action::ResizeUp,
                    Action::ResizeDown,
                ],
            ),
            (
                "Aplicación",
                &[
                    Action::OpenSettings,
                    Action::ZoomIn,
                    Action::ZoomOut,
                    Action::ZoomReset,
                ],
            ),
        ];
        for (title, actions) in groups {
            settings_section(ui, title, c, |ui| {
                for action in actions {
                    ui.horizontal(|ui| {
                        ui.add_sized(
                            [250.0, 22.0],
                            egui::Label::new(
                                RichText::new(action.label())
                                    .color(c.text)
                                    .size(11.5),
                            ),
                        );
                        let capturing = self.rebinding_shortcut == Some(*action);
                        let label = if capturing {
                            "Pulsa una combinación…".to_string()
                        } else {
                            self.shortcuts.binding(*action).display()
                        };
                        let btn = egui::Button::new(
                            RichText::new(label).monospace().color(
                                if capturing { c.accent } else { c.text },
                            ),
                        )
                        .min_size(egui::vec2(180.0, 24.0));
                        if ui.add(btn).clicked() {
                            self.rebinding_shortcut = Some(*action);
                            self.shortcut_error = None;
                        }
                        let is_default =
                            self.shortcuts.binding(*action) == action.default_binding();
                        if ui
                            .add_enabled(
                                !is_default,
                                egui::Button::new(
                                    RichText::new("↺")
                                        .color(if is_default { c.muted } else { c.text }),
                                ),
                            )
                            .on_hover_text("Restablecer atajo predeterminado")
                            .clicked()
                        {
                            self.shortcuts.reset(*action);
                            self.rebinding_shortcut = None;
                            self.shortcut_error = None;
                            self.save_settings();
                            self.set_status(format!(
                                "Atajo restablecido: {}",
                                action.label()
                            ));
                        }
                    });
                }
            });
            ui.add_space(6.0);
        }
        ui.add_space(4.0);
        if ui.button("Restablecer todos los atajos").clicked() {
            self.shortcuts = Shortcuts::default();
            self.rebinding_shortcut = None;
            self.shortcut_error = None;
            self.save_settings();
            self.set_status("Atajos restablecidos".to_string());
        }
        ui.add_space(6.0);
        ui.label(
            RichText::new(
                "Copiar/pegar (Ctrl+Shift+C / V), el zoom con Ctrl+rueda y el cambio rápido de pestaña son fijos y no se pueden reasignar aquí.",
            )
            .color(c.muted)
            .size(11.0),
        );
    }

    /// Settings page: quick help.
    pub(super) fn settings_page_ayuda(&mut self, ui: &mut egui::Ui, c: &SettingsColors) {
        ui.label(RichText::new("Ayuda").color(c.accent).strong().size(14.0));
        ui.label(
            RichText::new("Guía rápida de atajos, ratón y funciones de Glyph.")
                .color(c.muted)
                .size(11.5),
        );
        ui.add_space(10.0);

        settings_section(ui, "Atajos de teclado", c, |ui| {
            let quick_switch = if cfg!(target_os = "macos") {
                "⌘1 … ⌘9"
            } else {
                "Alt+1 … Alt+9"
            };
            let copy_paste = if cfg!(target_os = "macos") {
                "⌘C / ⌘V (también Ctrl+Shift+C / V)"
            } else {
                "Ctrl+Shift+C / V"
            };
            let items: [(String, &str); 15] = [
                (self.shortcuts.binding(Action::NewTab).display(), "Nueva pestaña"),
                (
                    self.shortcuts.binding(Action::CloseTab).display(),
                    "Cerrar pestaña",
                ),
                (
                    format!(
                        "{} / {}",
                        self.shortcuts.binding(Action::NextTab).display(),
                        self.shortcuts.binding(Action::PrevTab).display()
                    ),
                    "Cambiar de pestaña",
                ),
                (quick_switch.to_string(), "Ir a pestaña específica"),
                (
                    self.shortcuts.binding(Action::RenameTab).display(),
                    "Renombrar pestaña",
                ),
                (
                    self.shortcuts.binding(Action::SplitVertical).display(),
                    "Dividir en vertical",
                ),
                (
                    self.shortcuts.binding(Action::SplitHorizontal).display(),
                    "Dividir en horizontal",
                ),
                (
                    self.shortcuts.binding(Action::CloseWindow).display(),
                    "Cerrar ventana actual",
                ),
                (
                    format!(
                        "{} / {} / {} / {}",
                        self.shortcuts.binding(Action::FocusLeft).display(),
                        self.shortcuts.binding(Action::FocusRight).display(),
                        self.shortcuts.binding(Action::FocusUp).display(),
                        self.shortcuts.binding(Action::FocusDown).display()
                    ),
                    "Moverse entre paneles",
                ),
                (
                    format!(
                        "{} / {} / {} / {}",
                        self.shortcuts.binding(Action::ResizeLeft).display(),
                        self.shortcuts.binding(Action::ResizeRight).display(),
                        self.shortcuts.binding(Action::ResizeUp).display(),
                        self.shortcuts.binding(Action::ResizeDown).display()
                    ),
                    "Mover divisores",
                ),
                ("Tab / →".to_string(), "Aceptar sugerencia inline"),
                ("↑ / ↓".to_string(), "Historial de comandos"),
                (copy_paste.to_string(), "Copiar / pegar"),
                (
                    self.shortcuts.binding(Action::OpenSettings).display(),
                    "Abrir ajustes",
                ),
                ("Ctrl+scroll".to_string(), "Zoom continuo"),
            ];
            ui.columns(2, |cols| {
                for (i, (k, v)) in items.iter().enumerate() {
                    let col = if i < items.len() / 2 { &mut cols[0] } else { &mut cols[1] };
                    // Wrapped: long combinations ("Ctrl+Shift+← / …") must
                    // never overflow their column, or the ScrollArea grows
                    // frame after frame until it swallows the window.
                    col.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(k).color(c.accent).monospace().size(11.5));
                        ui.label(RichText::new("—").color(c.muted));
                        ui.label(RichText::new(*v).color(c.text).size(11.5));
                    });
                    col.add_space(4.0);
                }
            });
        });
        ui.add_space(8.0);

        settings_section(ui, "Ratón y selección", c, |ui| {
            let items = [
                ("Arrastrar", "Seleccionar texto"),
                ("Doble clic en texto", "Seleccionar palabra"),
                ("Triple clic", "Seleccionar línea (sin el prompt)"),
                ("⌘/Win + clic en URL", "Abrir en el navegador"),
                ("Clic derecho en panel", "Copiar / pegar / limpiar"),
                ("Doble clic en pestaña", "Renombrar y colorear"),
                ("Clic derecho en pestaña", "Menú de pestaña"),
                ("Doble clic en la barra", "Maximizar / restaurar"),
                ("Scroll", "Desplazar historial"),
                ("Ctrl+scroll", "Zoom de fuente"),
            ];
            for (k, v) in items {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(k).color(c.accent).monospace().size(11.5));
                    ui.label(RichText::new("—").color(c.muted));
                    ui.label(RichText::new(v).color(c.text).size(11.5));
                });
                ui.add_space(3.0);
            }
        });
        ui.add_space(8.0);

        settings_section(ui, "Sugerencias inline", c, |ui| {
            ui.label(
                RichText::new(
                    "Mientras escribes, Glyph sugiere el resto del comando basándose en tu historial de comandos (el de tu shell y el ejecutado en este panel).",
                )
                .color(c.text)
                .size(11.5),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new("Pulsa Tab o → para aceptar la sugerencia (Ctrl+→ acepta solo una palabra), o sigue escribiendo para ignorarla.")
                    .color(c.muted)
                    .size(11.5),
            );
        });
        ui.add_space(8.0);

        settings_section(ui, "Personalización", c, |ui| {
            ui.label(RichText::new("• Temas: 15 temas predefinidos con colores armónicos").color(c.text).size(11.5));
            ui.label(RichText::new("• Fuente: ajusta el tamaño con Ctrl+rueda, Ctrl+=/- o los botones A-/A+").color(c.text).size(11.5));
            ui.label(RichText::new("• Pestañas: renombra y asigna colores personalizados").color(c.text).size(11.5));
            ui.label(RichText::new("• Scrollback: hasta 10.000 líneas de historial").color(c.text).size(11.5));
        });
        ui.add_space(8.0);

        settings_section(ui, "Autoría", c, |ui| {
            ui.label(
                RichText::new("Glyph Terminal creado por Maalfer.")
                    .color(c.text)
                    .size(11.5),
            );
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("LinkedIn:").color(c.muted).size(11.5));
                ui.hyperlink_to(
                    "linkedin.com/in/maalfer1",
                    "https://www.linkedin.com/in/maalfer1",
                );
            });
        });
    }

}
