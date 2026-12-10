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
                let decoded =
                    unsafe { NSImage::initWithDataIgnoringOrientation(mtm.alloc(), &data) };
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

/// Handle files and folders opened from Finder, Spotlight, `open`, or a
/// LaunchServices default-app association.
///
/// Winit does not currently expose `application:openURLs:`. We add the optional
/// AppKit method to `NSObject`, where Winit's application delegate inherits it,
/// without replacing Winit's own delegate. Open requests are routed to a fresh
/// Glyph Terminal process; this also works when an app instance is already
/// running, and it also preserves launch-time `open` events.
pub fn register_open_urls_handler() {
    use objc2::runtime::{AnyClass, AnyObject, Imp, Sel};
    use objc2::{ffi, sel};

    const CLASS_NAME: &str = "NSObject";
    let selector: Sel = sel!(application:openURLs:);
    let Some(class) = AnyClass::get(CLASS_NAME) else {
        eprintln!("No se pudo registrar apertura desde macOS: clase {CLASS_NAME} no encontrada");
        return;
    };
    if class.instance_method(selector).is_some() {
        return;
    }

    unsafe extern "C" fn application_open_urls(
        _this: *mut AnyObject,
        _cmd: Sel,
        _application: *mut AnyObject,
        urls: *mut AnyObject,
    ) {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            for path in opened_paths(urls) {
                spawn_open_target(path);
            }
        }));
    }

    type OpenUrlsFn = unsafe extern "C" fn(*mut AnyObject, Sel, *mut AnyObject, *mut AnyObject);
    let imp: Imp = unsafe { std::mem::transmute(application_open_urls as OpenUrlsFn) };
    let encoding = b"v@:@@\0";
    let class_ptr = class as *const AnyClass as *mut ffi::objc_class;
    let added: u8 = unsafe {
        ffi::class_addMethod(
            class_ptr,
            selector.as_ptr(),
            Some(imp),
            encoding.as_ptr().cast(),
        )
    } as u8;
    // objc2 maps BOOL to `bool` on arm64 but `i8` on x86_64, hence the u8
    // normalization above (works on both ABIs).
    if added == 0 {
        eprintln!("No se pudo registrar application:openURLs: en Glyph Terminal");
    }
}

fn opened_paths(urls: *mut objc2::runtime::AnyObject) -> Vec<std::path::PathBuf> {
    use objc2::msg_send;
    use objc2::runtime::AnyObject;
    use std::ffi::{c_char, CStr};

    let mut paths = Vec::new();
    if urls.is_null() {
        return paths;
    }

    let count: usize = unsafe { msg_send![urls, count] };
    for index in 0..count {
        let url: *mut AnyObject = unsafe { msg_send![urls, objectAtIndex: index] };
        if url.is_null() {
            continue;
        }
        let is_file_url: bool = unsafe { msg_send![url, isFileURL] };
        if !is_file_url {
            continue;
        }
        let path_object: *mut AnyObject = unsafe { msg_send![url, path] };
        if path_object.is_null() {
            continue;
        }
        let c_path: *const c_char = unsafe { msg_send![path_object, UTF8String] };
        if c_path.is_null() {
            continue;
        }
        let path = unsafe { CStr::from_ptr(c_path) }
            .to_string_lossy()
            .into_owned();
        paths.push(std::path::PathBuf::from(path));
    }
    paths
}

fn spawn_open_target(path: std::path::PathBuf) {
    if current_invocation_has_targets() {
        return;
    }
    let Ok(executable) = std::env::current_exe() else {
        return;
    };

    let mut command = std::process::Command::new(executable);
    if path.is_dir() {
        command.arg("--cwd").arg(&path);
    } else {
        command.arg(&path);
    }
    let _ = command.spawn();
}

fn current_invocation_has_targets() -> bool {
    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "-V" | "--version" | "-h" | "--help" => return false,
            "--cwd" => return true,
            "--" => return arguments.next().is_some(),
            value if value.starts_with('-') => {}
            _ => return true,
        }
    }
    false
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
