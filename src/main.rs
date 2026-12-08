mod app;
mod pty;
mod terminal;

use anyhow::Result;
use app::GlyphApp;
use pty::PtyHandle;

fn main() -> Result<()> {
    env_logger::init();

    let cols: usize = 120;
    let rows: usize = 32;
    let pty = PtyHandle::spawn(None, cols as u16, rows as u16)?;

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Glyph Terminal")
            .with_inner_size([1120.0, 760.0])
            .with_min_inner_size([560.0, 340.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Glyph Terminal",
        options,
        Box::new(move |cc| Ok(Box::new(GlyphApp::new(cc, pty, cols, rows)))),
    )
    .map_err(|e| anyhow::anyhow!("eframe error: {e}"))?;

    Ok(())
}
