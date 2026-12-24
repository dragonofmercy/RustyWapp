//! Settings window, with the "About" page. Modal: the main window is disabled while it is open. Its page is local and can only drag the window: its controls are links caught here.

use crate::{lang, settings, ui};
use serde_json::json;
use tauri::webview::PageLoadEvent;
use tauri::{AppHandle, Manager, PhysicalPosition, Theme, WebviewWindowBuilder, WindowEvent};

pub const LABEL: &str = "settings";
const REPOSITORY: &str = "https://github.com/dragonofmercy/RustyWapp";
const RELEASES: &str = "https://github.com/dragonofmercy/RustyWapp/releases";

/// Never call it on the main thread: building a window there can deadlock.
pub fn show(app: &AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(LABEL) {
        return window.set_focus();
    }
    let Some(main) = app.get_window("main") else { return Ok(()) };
    let handle = app.clone();
    let settings = WebviewWindowBuilder::new(app, LABEL, ui::page(LABEL))
        .title(title())
        .inner_size(720.0, 512.0)
        // The page has our own title bar.
        .decorations(false)
        .resizable(false)
        .minimizable(false)
        .maximizable(false)
        .skip_taskbar(true)
        // Stays above the main window.
        .owner_raw(main.hwnd()?)
        // Shown once the page is there: no white flash.
        .visible(false)
        .on_navigation(move |url| {
            if let Some(code) = url.path().strip_prefix("/language-") {
                settings::set_language(&handle, lang::exists(code).then_some(code));
                return false;
            }
            if let Some(minutes) = url.path().strip_prefix("/pause-") {
                settings::set_notification_pause(&handle, minutes);
                return false;
            }
            match url.path() {
                "/autostart" => settings::toggle_autostart(&handle),
                "/minimized" => settings::toggle_start_minimized(&handle),
                "/tray" => settings::toggle_close_to_tray(&handle),
                "/theme-system" => set_theme(&handle, None),
                "/theme-light" => set_theme(&handle, Some(Theme::Light)),
                "/theme-dark" => set_theme(&handle, Some(Theme::Dark)),
                "/github" => open_link(REPOSITORY),
                "/releases" => open_link(RELEASES),
                "/close" => close(&handle),
                _ => return true,
            }
            false
        })
        .on_page_load(|window, page| {
            if page.event() == PageLoadEvent::Finished {
                refresh(window.app_handle());
                // Only now: a page that fails to load must not leave the app locked.
                enable_main(window.app_handle(), false);
                let _ = window.show();
                let _ = window.set_focus();
            }
        })
        .build()?;
    let handle = app.clone();
    settings.on_window_event(move |event| {
        if let WindowEvent::CloseRequested { .. } = event {
            enable_main(&handle, true);
        }
    });
    let (origin, outer, size) = (main.outer_position()?, main.outer_size()?, settings.outer_size()?);
    let center = |start: i32, outer: u32, size: u32| start + (outer as i32 - size as i32) / 2;
    settings.set_position(PhysicalPosition::new(center(origin.x, outer.width, size.width), center(origin.y, outer.height, size.height)))
}

fn title() -> String {
    format!("{} - RustyWapp", lang::t("settings"))
}

/// Shows the current settings, if the window is open.
pub fn refresh(app: &AppHandle) {
    let Some(window) = app.get_webview_window(LABEL) else { return };
    let _ = window.set_title(&title());
    let settings = json!({
        "language": settings::language(app).unwrap_or("system".to_owned()),
        "theme": settings::theme(app).map_or("system".to_owned(), |theme| theme.to_string()),
        "pause": settings::notification_pause(app),
        "autostart": settings::autostart(),
        // Not in debug builds: it would register the debug exe over the installed one.
        "canAutostart": !cfg!(debug_assertions),
        "minimized": settings::start_minimized(app),
        "tray": settings::close_to_tray(app),
        "version": app.package_info().version.to_string(),
        "tauri": tauri::VERSION,
    });
    if let Err(e) = ui::set_state(window.as_ref(), lang::state()).and_then(|()| ui::set_state(window.as_ref(), json!({ "settings": settings }))) {
        eprintln!("cannot show the settings: {e}");
    }
}

/// On another thread: the webviews change with the theme, and this is an event of one of them.
fn set_theme(app: &AppHandle, theme: Option<Theme>) {
    let app = app.clone();
    std::thread::spawn(move || {
        settings::set_theme(&app, theme);
        refresh(&app);
    });
}

fn open_link(url: &str) {
    if let Err(e) = open::that_detached(url) {
        eprintln!("cannot open link: {e}");
    }
}

/// To enable before the settings window goes away: Windows would give the focus to another app instead of a disabled window.
fn enable_main(app: &AppHandle, on: bool) {
    if let Some(main) = app.get_window("main")
        && let Err(e) = main.set_enabled(on)
    {
        eprintln!("cannot enable or disable the window: {e}");
    }
}

/// On another thread: it is called from an event of the webview it destroys.
fn close(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        if let Some(window) = app.get_webview_window(LABEL) {
            enable_main(&app, true);
            let _ = window.destroy();
        }
    });
}
