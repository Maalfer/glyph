//! Configurable keyboard shortcuts.
//!
//! Defaults live here and user overrides are persisted in the config file as
//! `shortcut.<action>=...`. The settings UI records new combinations and
//! rejects duplicates.

use eframe::egui::{self, Key, Modifiers};

/// Actions that can be bound to a keyboard shortcut.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum Action {
    NewTab = 0,
    CloseTab,
    NextTab,
    PrevTab,
    RenameTab,
    SplitVertical,
    SplitHorizontal,
    SplitMenu,
    ClosePane,
    CloseWindow,
    FocusLeft,
    FocusRight,
    FocusUp,
    FocusDown,
    ResizeLeft,
    ResizeRight,
    ResizeUp,
    ResizeDown,
    OpenSettings,
    ZoomIn,
    ZoomOut,
    ZoomReset,
}

/// All configurable actions, in the order shown in settings.
pub const ACTIONS: [Action; 22] = [
    Action::NewTab,
    Action::CloseTab,
    Action::NextTab,
    Action::PrevTab,
    Action::RenameTab,
    Action::SplitVertical,
    Action::SplitHorizontal,
    Action::SplitMenu,
    Action::ClosePane,
    Action::CloseWindow,
    Action::FocusLeft,
    Action::FocusRight,
    Action::FocusUp,
    Action::FocusDown,
    Action::ResizeLeft,
    Action::ResizeRight,
    Action::ResizeUp,
    Action::ResizeDown,
    Action::OpenSettings,
    Action::ZoomIn,
    Action::ZoomOut,
    Action::ZoomReset,
];

impl Action {
    pub fn index(self) -> usize {
        self as usize
    }

    /// Whether holding the shortcut should repeat every frame (layout/zoom only).
    pub fn is_repeatable(self) -> bool {
        matches!(
            self,
            Action::ResizeLeft
                | Action::ResizeRight
                | Action::ResizeUp
                | Action::ResizeDown
                | Action::ZoomIn
                | Action::ZoomOut
        )
    }

    /// Stable identifier used in the config file.
    pub fn id(self) -> &'static str {
        match self {
            Action::NewTab => "new_tab",
            Action::CloseTab => "close_tab",
            Action::NextTab => "next_tab",
            Action::PrevTab => "prev_tab",
            Action::RenameTab => "rename_tab",
            Action::SplitVertical => "split_vertical",
            Action::SplitHorizontal => "split_horizontal",
            Action::SplitMenu => "split_menu",
            Action::ClosePane => "close_pane",
            Action::CloseWindow => "close_window",
            Action::FocusLeft => "focus_left",
            Action::FocusRight => "focus_right",
            Action::FocusUp => "focus_up",
            Action::FocusDown => "focus_down",
            Action::ResizeLeft => "resize_left",
            Action::ResizeRight => "resize_right",
            Action::ResizeUp => "resize_up",
            Action::ResizeDown => "resize_down",
            Action::OpenSettings => "open_settings",
            Action::ZoomIn => "zoom_in",
            Action::ZoomOut => "zoom_out",
            Action::ZoomReset => "zoom_reset",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        ACTIONS.iter().copied().find(|a| a.id() == id)
    }

    /// Human-readable description (Spanish UI).
    pub fn label(self) -> &'static str {
        match self {
            Action::NewTab => "Nueva pestaña",
            Action::CloseTab => "Cerrar pestaña",
            Action::NextTab => "Pestaña siguiente",
            Action::PrevTab => "Pestaña anterior",
            Action::RenameTab => "Renombrar pestaña",
            Action::SplitVertical => "Dividir en vertical (lado a lado)",
            Action::SplitHorizontal => "Dividir en horizontal (arriba/abajo)",
            Action::SplitMenu => "Abrir menú de división",
            Action::ClosePane => "Cerrar panel activo",
            Action::CloseWindow => "Cerrar ventana actual",
            Action::FocusLeft => "Mover foco al panel izquierdo",
            Action::FocusRight => "Mover foco al panel derecho",
            Action::FocusUp => "Mover foco al panel superior",
            Action::FocusDown => "Mover foco al panel inferior",
            Action::ResizeLeft => "Mover divisor a la izquierda",
            Action::ResizeRight => "Mover divisor a la derecha",
            Action::ResizeUp => "Mover divisor hacia arriba",
            Action::ResizeDown => "Mover divisor hacia abajo",
            Action::OpenSettings => "Abrir ajustes",
            Action::ZoomIn => "Aumentar tamaño de fuente",
            Action::ZoomOut => "Reducir tamaño de fuente",
            Action::ZoomReset => "Restablecer tamaño de fuente",
        }
    }

    pub fn default_binding(self) -> Binding {
        match self {
            Action::NewTab => Binding::new(Key::T, true, true, false),
            Action::CloseTab => Binding::new(Key::W, true, true, false),
            Action::NextTab => Binding::new(Key::Tab, true, false, false),
            Action::PrevTab => Binding::new(Key::Tab, true, true, false),
            Action::RenameTab => Binding::new(Key::R, true, true, false),
            Action::SplitVertical => Binding::new(Key::Y, true, true, false),
            Action::SplitHorizontal => Binding::new(Key::H, true, true, false),
            Action::SplitMenu => Binding::new(Key::D, true, true, false),
            Action::ClosePane => Binding::new(Key::X, true, true, false),
            Action::CloseWindow => Binding::new(Key::Q, true, true, false),
            Action::FocusLeft => Binding::new(Key::ArrowLeft, false, true, false),
            Action::FocusRight => Binding::new(Key::ArrowRight, false, true, false),
            Action::FocusUp => Binding::new(Key::ArrowUp, false, true, false),
            Action::FocusDown => Binding::new(Key::ArrowDown, false, true, false),
            Action::ResizeLeft => Binding::new(Key::ArrowLeft, true, true, false),
            Action::ResizeRight => Binding::new(Key::ArrowRight, true, true, false),
            Action::ResizeUp => Binding::new(Key::ArrowUp, true, true, false),
            Action::ResizeDown => Binding::new(Key::ArrowDown, true, true, false),
            Action::OpenSettings => Binding::new(Key::Comma, true, false, false),
            Action::ZoomIn => Binding::new(Key::Equals, true, false, false),
            Action::ZoomOut => Binding::new(Key::Minus, true, false, false),
            Action::ZoomReset => Binding::new(Key::Num0, true, false, false),
        }
    }
}

/// A key plus its modifier state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Binding {
    pub key: Key,
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
}

impl Binding {
    pub const fn new(key: Key, ctrl: bool, shift: bool, alt: bool) -> Self {
        Self {
            key,
            ctrl,
            shift,
            alt,
        }
    }

    /// True when the pressed key and modifiers match this binding.
    pub fn matches(&self, key: Key, modifiers: Modifiers) -> bool {
        self.key == key
            && self.ctrl == modifiers.ctrl
            && self.shift == modifiers.shift
            && self.alt == modifiers.alt
            && !modifiers.mac_cmd
    }

    /// Pretty label for the UI: `Ctrl+Shift+T`, `Ctrl+Shift+→`.
    pub fn display(&self) -> String {
        let mut parts: Vec<&str> = Vec::new();
        if self.ctrl {
            parts.push("Ctrl");
        }
        if self.alt {
            parts.push("Alt");
        }
        if self.shift {
            parts.push("Shift");
        }
        parts.push(key_label(self.key));
        parts.join("+")
    }

    /// Canonical config representation: `ctrl+shift+t`.
    pub fn to_config(self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if self.ctrl {
            parts.push("ctrl".to_string());
        }
        if self.alt {
            parts.push("alt".to_string());
        }
        if self.shift {
            parts.push("shift".to_string());
        }
        parts.push(self.key.name().to_ascii_lowercase());
        parts.join("+")
    }

    /// Parse a config value such as `ctrl+shift+left`.
    pub fn parse(text: &str) -> Option<Self> {
        let mut ctrl = false;
        let mut shift = false;
        let mut alt = false;
        let mut key: Option<Key> = None;
        for raw in text.split('+') {
            let token = raw.trim();
            if token.is_empty() {
                continue;
            }
            match token.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => ctrl = true,
                "shift" => shift = true,
                "alt" | "option" | "opt" => alt = true,
                _ => {
                    if key.is_some() {
                        return None;
                    }
                    key = parse_key(token);
                }
            }
        }
        Some(Self {
            key: key?,
            ctrl,
            shift,
            alt,
        })
    }
}

fn parse_key(token: &str) -> Option<Key> {
    if let Some(key) = Key::from_name(token) {
        return Some(key);
    }
    // Config is lower-case ("t", "comma", "left"); egui expects "T", "Comma",
    // "Left" for most names, while digits already parse as-is.
    let mut chars = token.chars();
    let first = chars.next()?;
    let capitalized: String = first.to_uppercase().collect::<String>() + chars.as_str();
    Key::from_name(&capitalized)
}

fn key_label(key: Key) -> &'static str {
    match key {
        Key::ArrowLeft => "←",
        Key::ArrowRight => "→",
        Key::ArrowUp => "↑",
        Key::ArrowDown => "↓",
        Key::Comma => ",",
        Key::Equals => "=",
        Key::Minus => "-",
        Key::Plus => "+",
        Key::Space => "Espacio",
        Key::Enter => "Intro",
        Key::Escape => "Esc",
        Key::Backspace => "Retroceso",
        Key::Delete => "Supr",
        Key::Insert => "Ins",
        Key::Home => "Inicio",
        Key::End => "Fin",
        Key::PageUp => "RePág",
        Key::PageDown => "AvPág",
        _ => key.name(),
    }
}

/// Current binding for every configurable action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shortcuts {
    bindings: Vec<Binding>,
}

impl Default for Shortcuts {
    fn default() -> Self {
        let bindings = ACTIONS.iter().map(|a| a.default_binding()).collect();
        Self { bindings }
    }
}

impl Shortcuts {
    pub fn binding(&self, action: Action) -> Binding {
        self.bindings[action.index()]
    }

    /// Assign a new binding. Returns the action already using it, if any.
    pub fn try_set(&mut self, action: Action, binding: Binding) -> Result<(), Action> {
        if let Some(other) = ACTIONS
            .iter()
            .copied()
            .find(|a| *a != action && self.binding(*a) == binding)
        {
            return Err(other);
        }
        self.bindings[action.index()] = binding;
        Ok(())
    }

    pub fn reset(&mut self, action: Action) {
        self.bindings[action.index()] = action.default_binding();
    }

    /// True when `key` + `modifiers` is bound to any app action.
    pub fn is_bound(&self, key: Key, modifiers: Modifiers) -> bool {
        self.bindings.iter().any(|b| b.matches(key, modifiers))
    }

    /// True when the action was pressed this frame.
    ///
    /// Matches against the `modifiers` carried by each `Event::Key` rather than
    /// the frame-end `input.modifiers` so typing e.g. `Tab` followed by `Ctrl`
    /// within the same frame cannot falsely fire `Ctrl+Tab`.
    pub fn pressed(&self, action: Action, input: &egui::InputState) -> bool {
        let binding = self.binding(action);
        let allow_repeat = action.is_repeatable();
        input.events.iter().any(|ev| {
            matches!(
                ev,
                egui::Event::Key {
                    key,
                    pressed: true,
                    repeat,
                    modifiers,
                    ..
                } if (allow_repeat || !*repeat) && binding.matches(*key, *modifiers)
            )
        })
    }

    pub fn apply_config(&mut self, id: &str, value: &str) {
        if let (Some(action), Some(binding)) = (Action::from_id(id), Binding::parse(value)) {
            self.bindings[action.index()] = binding;
        }
    }

    /// Resolve duplicate bindings after loading a config: the first action
    /// (in display order) keeps the combination and the others fall back to
    /// their defaults. Per-line rejection is not possible — a line can
    /// legitimately collide with another action's *default* and win once
    /// that action's own rebind line is applied later.
    pub fn dedupe_bindings(&mut self) {
        let mut seen: Vec<Binding> = Vec::new();
        for action in ACTIONS {
            let binding = self.binding(action);
            if seen.contains(&binding) {
                self.reset(action);
            } else {
                seen.push(binding);
            }
        }
    }

    /// One-time migration for configs saved before the Ctrl+Shift+T (new
    /// tab) / Ctrl+Shift+Y (vertical split) rebind: those versions persisted
    /// their defaults wholesale (`Ctrl+Shift+N` / `Ctrl+Shift+T`), which
    /// would otherwise override the new defaults forever. Only exact
    /// old-default values are rewritten, so deliberate customizations
    /// survive, and a binding already taken by another action wins.
    pub fn migrate_tab_split_rebind(&mut self) {
        let old_split = Binding::new(Key::T, true, true, false);
        if self.binding(Action::SplitVertical) == old_split {
            // Moves the split off Ctrl+Shift+T first so the new-tab
            // migration below can take it without colliding.
            let _ = self.try_set(Action::SplitVertical, Binding::new(Key::Y, true, true, false));
        }
        let old_tab = Binding::new(Key::N, true, true, false);
        if self.binding(Action::NewTab) == old_tab {
            // Only when Ctrl+Shift+T is free; a custom binding on it wins.
            let _ = self.try_set(Action::NewTab, Binding::new(Key::T, true, true, false));
        }
    }

    /// One `shortcut.<id>=<binding>` line per action.
    pub fn config_lines(&self) -> String {
        let mut out = String::new();
        for action in ACTIONS {
            out.push_str(&format!(
                "shortcut.{}={}\n",
                action.id(),
                self.binding(action).to_config()
            ));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_requested_resize_and_split_keys() {
        let s = Shortcuts::default();
        assert_eq!(
            s.binding(Action::NewTab),
            Binding::new(Key::T, true, true, false)
        );
        assert_eq!(
            s.binding(Action::SplitVertical),
            Binding::new(Key::Y, true, true, false)
        );
        assert_eq!(
            s.binding(Action::SplitHorizontal),
            Binding::new(Key::H, true, true, false)
        );
        assert_eq!(
            s.binding(Action::ResizeLeft).display(),
            "Ctrl+Shift+←"
        );
        assert_eq!(
            s.binding(Action::ResizeDown).display(),
            "Ctrl+Shift+↓"
        );
    }

    #[test]
    fn migrates_stale_tab_split_rebind_defaults() {
        // A config saved before the rebind carries the old defaults.
        let mut s = Shortcuts::default();
        s.apply_config("new_tab", "ctrl+shift+n");
        s.apply_config("split_vertical", "ctrl+shift+t");
        s.migrate_tab_split_rebind();
        assert_eq!(
            s.binding(Action::NewTab),
            Binding::new(Key::T, true, true, false)
        );
        assert_eq!(
            s.binding(Action::SplitVertical),
            Binding::new(Key::Y, true, true, false)
        );

        // Deliberate customizations are untouched.
        let mut s = Shortcuts::default();
        s.apply_config("split_vertical", "ctrl+alt+v");
        s.apply_config("new_tab", "ctrl+alt+n");
        s.migrate_tab_split_rebind();
        assert_eq!(
            s.binding(Action::SplitVertical),
            Binding::new(Key::V, true, false, true)
        );
        assert_eq!(
            s.binding(Action::NewTab),
            Binding::new(Key::N, true, false, true)
        );

        // If another action deliberately holds Ctrl+Shift+T, new_tab keeps
        // its old binding instead of colliding with it.
        let mut s = Shortcuts::default();
        s.apply_config("close_tab", "ctrl+shift+t");
        s.apply_config("new_tab", "ctrl+shift+n");
        s.migrate_tab_split_rebind();
        assert_eq!(
            s.binding(Action::NewTab),
            Binding::new(Key::N, true, true, false)
        );
        assert_eq!(
            s.binding(Action::CloseTab),
            Binding::new(Key::T, true, true, false)
        );
    }

    #[test]
    fn defaults_match_requested_close_window_and_focus_keys() {
        let s = Shortcuts::default();
        assert_eq!(
            s.binding(Action::CloseWindow),
            Binding::new(Key::Q, true, true, false)
        );
        assert_eq!(s.binding(Action::CloseWindow).display(), "Ctrl+Shift+Q");
        assert_eq!(
            s.binding(Action::FocusLeft),
            Binding::new(Key::ArrowLeft, false, true, false)
        );
        assert_eq!(s.binding(Action::FocusLeft).display(), "Shift+←");
        assert_eq!(s.binding(Action::FocusRight).display(), "Shift+→");
        assert_eq!(s.binding(Action::FocusUp).display(), "Shift+↑");
        assert_eq!(s.binding(Action::FocusDown).display(), "Shift+↓");
    }

    #[test]
    fn new_actions_roundtrip_through_config() {
        let mut s = Shortcuts::default();
        s.apply_config("close_window", "ctrl+shift+w");
        assert_eq!(
            s.binding(Action::CloseWindow),
            Binding::new(Key::W, true, true, false)
        );
        s.apply_config("focus_left", "alt+left");
        assert_eq!(
            s.binding(Action::FocusLeft),
            Binding::new(Key::ArrowLeft, false, false, true)
        );
        assert!(s
            .config_lines()
            .contains("shortcut.focus_left=alt+left\n"));
    }

    #[test]
    fn config_roundtrip() {
        let mut s = Shortcuts::default();
        s.apply_config("split_vertical", "ctrl+alt+t");
        s.apply_config("resize_left", "ctrl+shift+left");
        assert_eq!(
            s.binding(Action::SplitVertical),
            Binding::new(Key::T, true, false, true)
        );
        assert_eq!(
            s.binding(Action::ResizeLeft),
            Binding::new(Key::ArrowLeft, true, true, false)
        );
        let line = s
            .config_lines()
            .lines()
            .find(|l| l.starts_with("shortcut.split_vertical="))
            .unwrap()
            .to_string();
        assert_eq!(line, "shortcut.split_vertical=ctrl+alt+t");
    }

    #[test]
    fn duplicate_bindings_are_rejected() {
        let mut s = Shortcuts::default();
        let duplicate = s.binding(Action::SplitHorizontal);
        assert_eq!(
            s.try_set(Action::NewTab, duplicate),
            Err(Action::SplitHorizontal)
        );
        // Reassigning the same action to its current binding is fine.
        assert_eq!(
            s.try_set(Action::SplitHorizontal, duplicate),
            Ok(())
        );
    }

    #[test]
    fn tab_then_ctrl_in_same_frame_does_not_trigger_next_tab() {
        let s = Shortcuts::default();
        let mut input = egui::InputState::default();
        // End-of-frame modifiers reflect Ctrl held, while the Tab key event had no modifiers.
        input.modifiers = Modifiers {
            ctrl: true,
            ..Modifiers::NONE
        };
        input.events.push(egui::Event::Key {
            key: Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        });
        assert!(!s.pressed(Action::NextTab, &input));

        // Actual Ctrl+Tab event triggers once, and ignores auto-repeat.
        input.events.clear();
        input.events.push(egui::Event::Key {
            key: Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: true,
            modifiers: Modifiers {
                ctrl: true,
                ..Modifiers::NONE
            },
        });
        assert!(!s.pressed(Action::NextTab, &input));

        input.events.push(egui::Event::Key {
            key: Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers {
                ctrl: true,
                ..Modifiers::NONE
            },
        });
        assert!(s.pressed(Action::NextTab, &input));
    }

    #[test]
    fn binding_rejects_macos_command_modifier() {
        let b = Binding::new(Key::Num1, false, false, false);
        assert!(!b.matches(
            Key::Num1,
            Modifiers {
                mac_cmd: true,
                command: true,
                ..Modifiers::NONE
            }
        ));
    }

    #[test]
    fn dedupe_bindings_resolves_hand_edited_duplicates() {
        // A hand-edited config binding two actions to one combination must
        // not fire both on every keystroke: the first action keeps it and
        // the other falls back to its default.
        let mut s = Shortcuts::default();
        s.apply_config("new_tab", "ctrl+alt+k");
        s.apply_config("close_tab", "ctrl+alt+k");
        s.dedupe_bindings();
        assert_eq!(
            s.binding(Action::NewTab),
            Binding::new(Key::K, true, false, true)
        );
        assert_eq!(
            s.binding(Action::CloseTab),
            Action::CloseTab.default_binding()
        );
        // Legitimate rebinds that pass through another action's default are
        // untouched (final state has no duplicates).
        let mut s = Shortcuts::default();
        s.apply_config("close_tab", "ctrl+shift+t");
        s.apply_config("new_tab", "ctrl+shift+n");
        s.dedupe_bindings();
        assert_eq!(
            s.binding(Action::CloseTab),
            Binding::new(Key::T, true, true, false)
        );
        assert_eq!(
            s.binding(Action::NewTab),
            Binding::new(Key::N, true, true, false)
        );
    }
}
