mod app;
mod icons;
#[cfg(target_os = "macos")]
mod macos_window;
mod pty;
mod session;
mod terminal;

use anyhow::Result;
use app::GlyphApp;
use pty::PtyHandle;

fn load_icon() -> Option<eframe::egui::viewport::IconData> {
    let bytes = include_bytes!("../assets/logo.png");
    let image = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (width, height) = image.dimensions();
    Some(eframe::egui::viewport::IconData {
        rgba: image.into_raw(),
        width,
        height,
    })
}

fn main() -> Result<()> {
    env_logger::init();

    // Handle CLI flags before spawning any PTY or GUI, so the binary stays
    // scriptable and testable (e.g. `brew test`).
    let mut iter = std::env::args().skip(1);
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-V" | "--version" => {
                println!("glyph-terminal {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "-h" | "--help" => {
                println!("Glyph Terminal - terminal moderna escrita en Rust");
                println!();
                println!("Uso: glyph-terminal [OPCION]");
                println!();
                println!("Sin opciones abre la ventana de Glyph Terminal.");
                println!();
                println!("Opciones:");
                println!("  -V, --version  Muestra la version y sale");
                println!("  -h, --help     Muestra esta ayuda y sale");
                return Ok(());
            }
            other => {
                eprintln!("Argumento desconocido: {other}");
                eprintln!("Prueba 'glyph-terminal --help' para ver las opciones disponibles.");
                std::process::exit(2);
            }
        }
    }

    let cols: u16 = 120;
    let rows: u16 = 32;

    #[cfg(target_os = "macos")]
    crate::macos_window::set_dock_icon();

    let (shell, cwd) = app::initial_spawn_params();
    let pty = PtyHandle::spawn(shell, cwd, cols, rows)?;

    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title("Glyph Terminal")
        .with_app_id("glyph-terminal")
        .with_inner_size([1100.0, 720.0])
        .with_min_inner_size([500.0, 300.0])
        .with_decorations(false)
        // Transparent surface on macOS so the rounded window corners (applied
        // natively in macos_window.rs) reveal the desktop instead of a black
        // square corner.
        .with_transparent(cfg!(target_os = "macos"));

    if let Some(icon) = load_icon() {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Glyph Terminal",
        options,
        Box::new(move |cc| {
            Ok(Box::new(GlyphApp::new(
                cc,
                pty,
                cols as usize,
                rows as usize,
            )))
        }),
    )
    .map_err(|e| anyhow::anyhow!("eframe error: {e}"))?;

    Ok(())
}
