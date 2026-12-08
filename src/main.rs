mod app;
mod icons;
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

    let cols: u16 = 120;
    let rows: u16 = 32;

    let (shell, cwd) = app::initial_spawn_params();
    let pty = PtyHandle::spawn(shell, cwd, cols, rows)?;

    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title("Glyph Terminal")
        .with_app_id("glyph-terminal")
        .with_inner_size([1100.0, 720.0])
        .with_min_inner_size([500.0, 300.0])
        .with_decorations(false)
        .with_transparent(false);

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
