//! Native macOS window polish: rounded corners like standard apps.
//!
//! The window is borderless (`ViewportBuilder::with_decorations(false)`), and
//! macOS renders borderless windows with square corners. Standard macOS
//! windows are rounded (~10pt, Big Sur and later), so we replicate that by
//! clipping the content view's layer and making the window background
//! transparent: the corners then see through to the desktop exactly like any
//! native window, and the shadow follows the rounded shape.

use objc2::rc::Retained;
use objc2_app_kit::{NSApplication, NSColor, NSImage, NSView, NSWindow};
use objc2_foundation::{MainThreadMarker, NSData};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::cell::RefCell;

thread_local! {
    /// Decoded logo, cached on the main thread so repeated icon re-asserts
    /// do not re-decode the PNG every time.
    static DOCK_ICON: RefCell<Option<Retained<NSImage>>> = const { RefCell::new(None) };
}

/// Corner radius of native macOS windows (Big Sur and later).
const CORNER_RADIUS: f64 = 10.0;

/// Give the running process the app logo as its Dock icon.
///
/// Launching the bare binary (brew formula, `cargo run`) has no .app bundle,
/// so macOS shows the generic executable icon. Setting the application icon
/// image fixes the Dock, the Cmd+Tab switcher and mission control.
///
/// Safe to call repeatedly: AppKit can reset the icon on app activation,
/// fullscreen transitions or space changes, so callers re-assert it
/// periodically for the whole lifetime of the app.
pub fn set_dock_icon() {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    DOCK_ICON.with(|cell| {
        let mut slot = cell.borrow_mut();
        let image = match slot.as_ref() {
            Some(image) => image.clone(),
            None => {
                let bytes: &[u8] = include_bytes!("../assets/logo.png");
                let data = unsafe {
                    NSData::dataWithBytes_length(
                        bytes.as_ptr() as *mut core::ffi::c_void,
                        bytes.len(),
                    )
                };
                let decoded = unsafe {
                    NSImage::initWithDataIgnoringOrientation(mtm.alloc(), &data)
                };
                let Some(image) = decoded else {
                    return;
                };
                *slot = Some(image.clone());
                image
            }
        };
        unsafe {
            NSApplication::sharedApplication(mtm).setApplicationIconImage(Some(&image));
        }
    });
}

/// Attempt to round the corners of the main window.
///
/// Returns `true` once applied. The window handle only becomes valid from the
/// first rendered frame, so callers should keep retrying until this succeeds.
pub fn apply_rounded_corners(frame: &eframe::Frame) -> bool {
    let Ok(handle) = frame.window_handle() else {
        return false;
    };
    let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
        return false;
    };

    let Some(view) = (unsafe { Retained::retain(appkit.ns_view.as_ptr() as *mut NSView) }) else {
        return false;
    };
    let Some(window) = view.window() else {
        return false;
    };

    unsafe {
        // Transparent background so the clipped corners reveal the desktop.
        window.setBackgroundColor(Some(&NSColor::clearColor()));
        window.setOpaque(false);
        window.setHasShadow(true);

        if let Some(content) = window.contentView() {
            content.setWantsLayer(true);
            if let Some(layer) = unsafe { content.layer() } {
                layer.setCornerRadius(CORNER_RADIUS);
                layer.setMasksToBounds(true);
            }
        }

        // Recompute the shadow so it hugs the rounded shape.
        window.invalidateShadow();
    }

    true
}
