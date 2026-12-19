//! Native macOS window integration.
//!
//! Glyph keeps its custom tab bar, but on macOS the window uses the system
//! title bar: AppKit draws the real traffic lights (close/minimize/zoom) and
//! the tab bar extends behind a transparent title bar, like Safari or Xcode.
//!
//! The settings entry also lives where macOS users expect it: in the native
//! menu bar (`Glyph Terminal > Ajustes…`, `⌘,`). Menu actions are queued here
//! and drained by the egui app on the next frame.

use crate::i18n::{tr, Msg};
use eframe::egui;
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, Imp, Sel};
use objc2::{ffi, msg_send, sel};
use objc2_app_kit::{NSApplication, NSEventModifierFlags, NSImage, NSMenu, NSMenuItem};
use objc2_foundation::{MainThreadMarker, NSData, NSString};
use std::cell::RefCell;
use std::sync::{Mutex, OnceLock};

thread_local! {
    /// Decoded logo, cached on the main thread so repeated icon re-asserts
    /// do not re-decode the PNG every time.
    static DOCK_ICON: RefCell<Option<Retained<NSImage>>> = const { RefCell::new(None) };
}

/// Actions that the native menu bar can ask the egui app to perform.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuCommand {
    OpenSettings,
    NewTab,
    CloseTab,
    SplitVertical,
    SplitHorizontal,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    ToggleMaximized,
    ToggleFullscreen,
}

impl MenuCommand {
    fn tag(self) -> isize {
        match self {
            Self::OpenSettings => 1,
            Self::NewTab => 2,
            Self::CloseTab => 3,
            Self::SplitVertical => 4,
            Self::SplitHorizontal => 5,
            Self::ZoomIn => 6,
            Self::ZoomOut => 7,
            Self::ZoomReset => 8,
            Self::ToggleMaximized => 9,
            Self::ToggleFullscreen => 10,
        }
    }

    fn from_tag(tag: isize) -> Option<Self> {
        Some(match tag {
            1 => Self::OpenSettings,
            2 => Self::NewTab,
            3 => Self::CloseTab,
            4 => Self::SplitVertical,
            5 => Self::SplitHorizontal,
            6 => Self::ZoomIn,
            7 => Self::ZoomOut,
            8 => Self::ZoomReset,
            9 => Self::ToggleMaximized,
            10 => Self::ToggleFullscreen,
            _ => return None,
        })
    }
}

/// Commands clicked in the native menu but not applied yet. AppKit callbacks
/// run outside of egui's update, so they are queued and drained at the start
/// of the next frame.
static PENDING_MENU_COMMANDS: Mutex<Vec<MenuCommand>> = Mutex::new(Vec::new());

/// egui context used to wake the UI once a menu command is queued. Set once
/// the app is created (menu actions can only happen after that).
static UI_CONTEXT: OnceLock<egui::Context> = OnceLock::new();

const CMD: NSEventModifierFlags = NSEventModifierFlags::NSEventModifierFlagCommand;
const SHIFT: NSEventModifierFlags = NSEventModifierFlags::NSEventModifierFlagShift;
const OPTION: NSEventModifierFlags = NSEventModifierFlags::NSEventModifierFlagOption;
const CONTROL: NSEventModifierFlags = NSEventModifierFlags::NSEventModifierFlagControl;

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

/// Install Glyph's native macOS menu bar.
///
/// Winit installs a minimal default menu (About/Hide/Quit) right before the
/// app is created; winit explicitly allows replacing it from
/// `applicationDidFinishLaunching` onward. Glyph installs a complete Spanish
/// menu that also exposes Ajustes (`⌘,`) and the main terminal actions.
///
/// Must run on the main thread (it does, from `GlyphApp::new`).
pub fn install_menu(ctx: &egui::Context) {
    let _ = UI_CONTEXT.set(ctx.clone());

    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    if !register_menu_action_method() {
        eprintln!("No se pudo registrar el menú nativo de Glyph Terminal");
        return;
    }

    let app = NSApplication::sharedApplication(mtm);
    let menubar = NSMenu::new(mtm);

    // --- Menú de la aplicación -------------------------------------------
    let app_menu_item = NSMenuItem::new(mtm);
    let app_menu = NSMenu::new(mtm);
    unsafe { app_menu.setTitle(&NSString::from_str("Glyph Terminal")) };
    app_menu.addItem(&menu_item(
        mtm,
        tr(Msg::MenuAbout),
        Some(sel!(orderFrontStandardAboutPanel:)),
        None,
        None,
    ));
    app_menu.addItem(&NSMenuItem::separatorItem(mtm));
    app_menu.addItem(&menu_item(
        mtm,
        tr(Msg::MenuSettings),
        Some(sel!(glyphMenuCommand:)),
        Some((",", CMD)),
        Some(MenuCommand::OpenSettings),
    ));
    app_menu.addItem(&NSMenuItem::separatorItem(mtm));

    let services_menu = NSMenu::new(mtm);
    unsafe { services_menu.setTitle(&NSString::from_str(tr(Msg::MenuServices))) };
    let services_item = menu_item(mtm, tr(Msg::MenuServices), None, None, None);
    services_item.setSubmenu(Some(&services_menu));
    app_menu.addItem(&services_item);

    app_menu.addItem(&NSMenuItem::separatorItem(mtm));
    app_menu.addItem(&menu_item(
        mtm,
        tr(Msg::MenuHideApp),
        Some(sel!(hide:)),
        Some(("h", CMD)),
        None,
    ));
    app_menu.addItem(&menu_item(
        mtm,
        tr(Msg::MenuHideOthers),
        Some(sel!(hideOtherApplications:)),
        Some(("h", CMD | OPTION)),
        None,
    ));
    app_menu.addItem(&menu_item(
        mtm,
        tr(Msg::MenuShowAll),
        Some(sel!(unhideAllApplications:)),
        None,
        None,
    ));
    app_menu.addItem(&NSMenuItem::separatorItem(mtm));
    app_menu.addItem(&menu_item(
        mtm,
        tr(Msg::MenuQuit),
        Some(sel!(terminate:)),
        Some(("q", CMD)),
        None,
    ));
    app_menu_item.setSubmenu(Some(&app_menu));
    menubar.addItem(&app_menu_item);

    // --- Terminal ---------------------------------------------------------
    let terminal_menu = NSMenu::new(mtm);
    unsafe { terminal_menu.setTitle(&NSString::from_str("Terminal")) };
    terminal_menu.addItem(&menu_item(
        mtm,
        tr(Msg::ShortcutNewTab),
        Some(sel!(glyphMenuCommand:)),
        Some(("t", CMD)),
        Some(MenuCommand::NewTab),
    ));
    terminal_menu.addItem(&menu_item(
        mtm,
        tr(Msg::ShortcutCloseTab),
        Some(sel!(glyphMenuCommand:)),
        Some(("w", CMD)),
        Some(MenuCommand::CloseTab),
    ));
    terminal_menu.addItem(&NSMenuItem::separatorItem(mtm));
    terminal_menu.addItem(&menu_item(
        mtm,
        tr(Msg::MenuSplitSide),
        Some(sel!(glyphMenuCommand:)),
        Some(("d", CMD)),
        Some(MenuCommand::SplitVertical),
    ));
    terminal_menu.addItem(&menu_item(
        mtm,
        tr(Msg::MenuSplitTopBottom),
        Some(sel!(glyphMenuCommand:)),
        Some(("d", CMD | SHIFT)),
        Some(MenuCommand::SplitHorizontal),
    ));
    terminal_menu.addItem(&NSMenuItem::separatorItem(mtm));
    terminal_menu.addItem(&menu_item(
        mtm,
        tr(Msg::ShortcutZoomIn),
        Some(sel!(glyphMenuCommand:)),
        Some(("+", CMD)),
        Some(MenuCommand::ZoomIn),
    ));
    terminal_menu.addItem(&menu_item(
        mtm,
        tr(Msg::ShortcutZoomOut),
        Some(sel!(glyphMenuCommand:)),
        Some(("-", CMD)),
        Some(MenuCommand::ZoomOut),
    ));
    terminal_menu.addItem(&menu_item(
        mtm,
        tr(Msg::ShortcutZoomReset),
        Some(sel!(glyphMenuCommand:)),
        Some(("0", CMD)),
        Some(MenuCommand::ZoomReset),
    ));
    let terminal_item = menu_item(mtm, "Terminal", None, None, None);
    terminal_item.setSubmenu(Some(&terminal_menu));
    menubar.addItem(&terminal_item);

    // --- Ventana ----------------------------------------------------------
    let window_menu = NSMenu::new(mtm);
    unsafe { window_menu.setTitle(&NSString::from_str(tr(Msg::MenuWindow))) };
    window_menu.addItem(&menu_item(
        mtm,
        tr(Msg::WindowMinimize),
        Some(sel!(performMiniaturize:)),
        Some(("m", CMD)),
        None,
    ));
    window_menu.addItem(&menu_item(
        mtm,
        "Zoom",
        Some(sel!(glyphMenuCommand:)),
        None,
        Some(MenuCommand::ToggleMaximized),
    ));
    window_menu.addItem(&NSMenuItem::separatorItem(mtm));
    window_menu.addItem(&menu_item(
        mtm,
        tr(Msg::MenuFullscreen),
        Some(sel!(glyphMenuCommand:)),
        Some(("f", CONTROL | CMD)),
        Some(MenuCommand::ToggleFullscreen),
    ));
    let window_item = menu_item(mtm, "Ventana", None, None, None);
    window_item.setSubmenu(Some(&window_menu));
    menubar.addItem(&window_item);

    unsafe {
        app.setServicesMenu(Some(&services_menu));
        app.setMainMenu(Some(&menubar));
    }
}

/// Drain the commands queued by the native menu bar (once per frame).
pub fn take_pending_commands() -> Vec<MenuCommand> {
    PENDING_MENU_COMMANDS
        .lock()
        .map(|mut queue| std::mem::take(&mut *queue))
        .unwrap_or_default()
}

fn enqueue_command(command: MenuCommand) {
    if let Ok(mut queue) = PENDING_MENU_COMMANDS.lock() {
        queue.push(command);
    }
    // The window renders on demand (idle windows schedule no frames), so a
    // menu click must wake egui explicitly.
    if let Some(ctx) = UI_CONTEXT.get() {
        ctx.request_repaint();
    }
}

/// Build one `NSMenuItem`. `command` items use the shared target-action
/// selector and carry the command in their `tag`; `key` is an optional
/// `(key equivalent, modifiers)` pair.
fn menu_item(
    mtm: MainThreadMarker,
    title: &str,
    action: Option<Sel>,
    key: Option<(&str, NSEventModifierFlags)>,
    command: Option<MenuCommand>,
) -> Retained<NSMenuItem> {
    let title = NSString::from_str(title);
    let (key_equivalent, modifiers) = match key {
        Some((key, modifiers)) => (NSString::from_str(key), modifiers),
        None => (NSString::from_str(""), CMD),
    };
    let item = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(mtm.alloc(), &title, action, &key_equivalent)
    };
    if let Some(command) = command {
        unsafe { item.setTag(command.tag()) };
    }
    if key.is_some() {
        item.setKeyEquivalentModifierMask(modifiers);
    }
    item
}

/// Add `glyphMenuCommand:` to `NSObject` (winit's app delegate inherits it),
/// so a nil-target menu item can deliver the click to us. Reuses the same
/// minimal `class_addMethod` approach as `application:openURLs:` below.
fn register_menu_action_method() -> bool {
    let selector: Sel = sel!(glyphMenuCommand:);
    let Some(class) = AnyClass::get("NSObject") else {
        return false;
    };
    if class.instance_method(selector).is_some() {
        return true;
    }

    unsafe extern "C" fn glyph_menu_command(
        _this: *mut AnyObject,
        _cmd: Sel,
        sender: *mut AnyObject,
    ) {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if sender.is_null() {
                return;
            }
            let tag: isize = unsafe { msg_send![sender, tag] };
            if let Some(command) = MenuCommand::from_tag(tag) {
                enqueue_command(command);
            }
        }));
    }

    type MenuActionFn = unsafe extern "C" fn(*mut AnyObject, Sel, *mut AnyObject);
    let imp: Imp = unsafe { std::mem::transmute(glyph_menu_command as MenuActionFn) };
    let encoding = b"v@:@\0";
    let class_ptr = class as *const AnyClass as *mut ffi::objc_class;
    let added: u8 = unsafe {
        ffi::class_addMethod(
            class_ptr,
            selector.as_ptr(),
            Some(imp),
            encoding.as_ptr().cast(),
        )
    } as u8;
    added != 0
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

fn opened_paths(urls: *mut AnyObject) -> Vec<std::path::PathBuf> {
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
