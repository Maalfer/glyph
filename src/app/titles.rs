//! Tab title resolution and theme descriptions.

/// Compute the visible title for a tab that is not manually renamed.
///
/// A freshly created tab keeps a temporary "Nueva Pestaña - <dir>" label. As
/// soon as the shell changes directory for the first time, the label drops the
/// prefix and starts following the current directory like older tabs do.
pub(super) fn resolve_tab_title(
    new_tab_title_pending: &mut bool,
    initial_cwd: &mut Option<String>,
    cwd: Option<String>,
    fallback: String,
) -> String {
    let default_name = match cwd
        .as_deref()
        .map(short_cwd_name)
        .filter(|s| !s.is_empty())
    {
        Some(name) => name,
        // A brand-new tab starts in the home directory. If the OS has not
        // reported the cwd yet, show "~" instead of a generic window title.
        None if *new_tab_title_pending => "~".to_string(),
        None if fallback.trim().is_empty() => "Shell".to_string(),
        None => fallback,
    };
    if *new_tab_title_pending {
        match (initial_cwd.as_deref(), cwd.as_deref()) {
            // The shell changed directory: stop showing the temporary
            // "Nueva Pestaña - <dir>" label and follow the cwd again.
            (Some(initial), Some(current)) if initial != current => {
                *new_tab_title_pending = false;
            }
            // The OS did not report a cwd at spawn time (e.g. Windows). Treat
            // the first report as the startup directory, not a `cd`.
            (None, Some(current)) => {
                *initial_cwd = Some(current.to_string());
            }
            _ => {}
        }
    }
    if *new_tab_title_pending {
        format!("Nueva Pestaña - {default_name}")
    } else {
        default_name
    }
}

pub(super) fn short_cwd_name(path: &str) -> String {
    if path.is_empty() {
        return "Shell".to_string();
    }
    let home = std::env::var("HOME")
        .ok()
        .or_else(|| std::env::var("USERPROFILE").ok());
    if let Some(home) = home.as_deref() {
        if path == home {
            return "~".to_string();
        }
    }
    let normalized = path.replace('\\', "/");
    // `next_back` walks the segments from the end: the short name is the
    // last non-empty segment, so there is no need to scan from the front.
    normalized
        .trim_end_matches('/')
        .split('/').rfind(|s| !s.is_empty())
        .map(|s| s.to_string())
        .unwrap_or_else(|| path.to_string())
}

pub(super) fn theme_description(name: &str) -> &'static str {
    match name {
        "Oscuro" => "Oscuro moderno y limpio",
        "Tokyo Night" => "Azul noche inspirado en Tokio",
        "Catppuccin Mocha" => "Suave, pastel y cómodo",
        "Dracula" => "El clásico púrpura vibrante",
        "Gruvbox Dark" => "Retro cálido de contraste medio",
        "One Dark" => "El gris azulado de Atom",
        "Rosé Pine" => "Elegante, apagado y rosado",
        "Everforest" => "Verde bosque relajante",
        "Kanagawa" => "Tinta japonesa azul y crema",
        "Nord" => "Azules fríos del norte",
        "Monokai" => "Contraste cálido clásico",
        "Cyberpunk" => "Neón rosa y verde sobre negro",
        "Solarized Dark" => "Paleta Solarized para sesiones largas",
        "Claro" => "Tema claro para entornos iluminados",
        "Solarized Light" => "Solarized en versión clara",
        _ => "Tema personalizado",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn short_cwd_name_uses_last_segment() {
        assert_eq!(short_cwd_name("/home/mario/Escritorio/Glyph"), "Glyph");
        assert_eq!(short_cwd_name("/"), "/");
    }

    #[test]
    fn short_cwd_name_windows_path() {
        assert_eq!(short_cwd_name(r"C:\Users\Mario\Desktop"), "Desktop");
    }
    #[test]
    fn new_tab_title_keeps_prefix_until_first_cd() {
        let mut pending = true;
        let mut initial = Some("/tmp/proyectos".to_string());
        let fallback = "Glyph Terminal".to_string();

        assert_eq!(
            resolve_tab_title(
                &mut pending,
                &mut initial,
                Some("/tmp/proyectos".to_string()),
                fallback.clone(),
            ),
            "Nueva Pestaña - proyectos"
        );
        assert!(pending);

        assert_eq!(
            resolve_tab_title(
                &mut pending,
                &mut initial,
                Some("/tmp/proyectos/src".to_string()),
                fallback,
            ),
            "src"
        );
        assert!(!pending);
    }

    #[test]
    fn new_tab_title_without_known_cwd_uses_home_placeholder() {
        let mut pending = true;
        let mut initial = None;
        assert_eq!(
            resolve_tab_title(
                &mut pending,
                &mut initial,
                None,
                "Glyph Terminal".to_string(),
            ),
            "Nueva Pestaña - ~"
        );
        assert!(pending);
        assert!(initial.is_none());
    }

    #[test]
    fn new_tab_title_learns_first_reported_cwd() {
        let mut pending = true;
        let mut initial = None;
        let fallback = "Glyph Terminal".to_string();

        assert_eq!(
            resolve_tab_title(
                &mut pending,
                &mut initial,
                Some("/tmp/glyph".to_string()),
                fallback.clone(),
            ),
            "Nueva Pestaña - glyph"
        );
        assert!(pending);
        assert_eq!(initial.as_deref(), Some("/tmp/glyph"));

        // Reporting the same startup directory is not a `cd`.
        assert_eq!(
            resolve_tab_title(
                &mut pending,
                &mut initial,
                Some("/tmp/glyph".to_string()),
                fallback.clone(),
            ),
            "Nueva Pestaña - glyph"
        );
        assert!(pending);

        assert_eq!(
            resolve_tab_title(
                &mut pending,
                &mut initial,
                Some("/tmp/otro".to_string()),
                fallback,
            ),
            "otro"
        );
        assert!(!pending);
    }
}
