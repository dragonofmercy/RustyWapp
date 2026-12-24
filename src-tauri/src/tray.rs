use crate::{about, settings, updates};
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

/// "Install update X" is only in the menu once an update is found.
struct UpdateOffer {
    menu: Menu<Wry>,
    item: MenuItem<Wry>,
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Open", true, None::<&str>)?;
    // Disabled in debug builds: it would register the debug exe over the installed one.
    let autostart = CheckMenuItem::with_id(app, "autostart", "Start with Windows", !cfg!(debug_assertions), settings::autostart(), None::<&str>)?;
    let minimized = CheckMenuItem::with_id(app, "minimized", "Open minimized", true, settings::start_minimized(app), None::<&str>)?;
    let check = MenuItem::with_id(app, "check-updates", "Check for updates", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &PredefinedMenuItem::separator(app)?, &autostart, &minimized, &check, &PredefinedMenuItem::separator(app)?, &quit])?;

    let item = MenuItem::with_id(app, "install-update", "", true, None::<&str>)?;
    app.manage(UpdateOffer { menu: menu.clone(), item });

    TrayIconBuilder::new()
        .icon(app.default_window_icon().cloned().expect("bundle has an icon"))
        .tooltip("RustyWapp")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| match event.id().as_ref() {
            "open" => show_window(app),
            // The checkmark is set back from the real state, in case the change failed.
            "autostart" => {
                if let Err(e) = settings::set_autostart(!settings::autostart()) {
                    eprintln!("cannot change autostart: {e}");
                }
                let _ = autostart.set_checked(settings::autostart());
            }
            "minimized" => {
                if let Err(e) = settings::set_start_minimized(app, !settings::start_minimized(app)) {
                    eprintln!("cannot change start minimized: {e}");
                }
                let _ = minimized.set_checked(settings::start_minimized(app));
            }
            "check-updates" => updates::check_now(app),
            "install-update" => updates::install(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_window(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

pub fn offer_update(app: &AppHandle, version: &str) {
    let offer = app.state::<UpdateOffer>();
    let _ = offer.item.set_text(format!("Install update {version}"));
    if offer.menu.get("install-update").is_none() {
        let _ = offer.menu.prepend(&offer.item);
    }
}

pub fn show_window(app: &AppHandle) {
    if let Some(window) = app.get_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        // The main window is disabled while "About" is open.
        if let Some(about) = app.get_webview_window(about::LABEL) {
            let _ = about.set_focus();
            return;
        }
        let _ = window.set_focus();
    }
    // Not the title bar: the user can type at once.
    if let Some(whatsapp) = app.get_webview("main") {
        let _ = whatsapp.set_focus();
    }
}
