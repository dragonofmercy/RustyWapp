//! Settings window, with the "About" page. Modal: the main window is disabled while it is open. `run` does what its controls ask.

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
    // Now: once minimized, the main window has no real position.
    let (origin, outer) = (main.outer_position()?, main.outer_size()?);
    let settings = WebviewWindowBuilder::new(app, LABEL, ui::page(LABEL))
        .title(title())
        .inner_size(720.0, 572.0)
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
        .on_navigation(ui::on_action(app, run))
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
        match event {
            // Before the window goes away: Windows would give the focus to another app instead of a disabled window.
            WindowEvent::CloseRequested { .. } => enable_main(&handle, true),
            // Not the title bar, whose button opened the settings.
            WindowEvent::Destroyed => {
                if let Some(whatsapp) = handle.get_webview("main") {
                    let _ = whatsapp.set_focus();
                }
            }
            _ => {}
        }
    });
    let size = settings.outer_size()?;
    let center = |start: i32, outer: u32, size: u32| start + (outer as i32 - size as i32) / 2;
    settings.set_position(PhysicalPosition::new(center(origin.x, outer.width, size.width), center(origin.y, outer.height, size.height)))
}

fn run(app: &AppHandle, action: &str) -> tauri::Result<()> {
    if let Some(code) = action.strip_prefix("language-") {
        settings::set_language(app, lang::exists(code).then_some(code));
    } else if let Some(minutes) = action.strip_prefix("pause-") {
        settings::set_notification_pause(app, minutes);
    } else if let Some(percent) = action.strip_prefix("zoom-") {
        settings::set_zoom(app, percent);
    }
    match action {
        "autostart" => settings::toggle_autostart(app),
        "minimized" => settings::toggle_start_minimized(app),
        "tray" => settings::toggle_close_to_tray(app),
        "theme-system" => settings::set_theme(app, None),
        "theme-light" => settings::set_theme(app, Some(Theme::Light)),
        "theme-dark" => settings::set_theme(app, Some(Theme::Dark)),
        "github" => crate::open_link(REPOSITORY),
        "releases" => crate::open_link(RELEASES),
        "close" => {
            if let Some(window) = app.get_webview_window(LABEL) {
                window.close()?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn title() -> String {
    format!("{} - RustyWapp", lang::t("settings"))
}

/// Shows the current settings, if the window is open.
pub fn refresh(app: &AppHandle) {
    let Some(window) = app.get_webview_window(LABEL) else { return };
    let _ = window.set_title(&title());
    let mut state = lang::state();
    state["settings"] = json!({
        "language": settings::language(app).unwrap_or("system".to_owned()),
        "theme": settings::theme(app).map_or("system".to_owned(), |theme| theme.to_string()),
        "zoom": settings::zoom(app),
        "pause": settings::notification_pause(app),
        "autostart": settings::autostart(),
        "canAutostart": settings::CAN_AUTOSTART,
        "minimized": settings::start_minimized(app),
        "tray": settings::close_to_tray(app),
        "version": app.package_info().version.to_string(),
        "tauri": tauri::VERSION,
    });
    if let Err(e) = ui::set_state(window.as_ref(), state) {
        eprintln!("cannot show the settings: {e}");
    }
}

fn enable_main(app: &AppHandle, on: bool) {
    if let Some(main) = app.get_window("main")
        && let Err(e) = main.set_enabled(on)
    {
        eprintln!("cannot enable or disable the window: {e}");
    }
}
