use crate::settings;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Ouvrir", true, None::<&str>)?;
    // Disabled in debug builds: it would register the debug exe over the installed one.
    let autostart = CheckMenuItem::with_id(app, "autostart", "Lancer au démarrage de Windows", !cfg!(debug_assertions), settings::autostart(), None::<&str>)?;
    let minimized = CheckMenuItem::with_id(app, "minimized", "Ouvrir en mode réduit", true, settings::start_minimized(app), None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quitter", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &PredefinedMenuItem::separator(app)?, &autostart, &minimized, &PredefinedMenuItem::separator(app)?, &quit])?;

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

pub fn show_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}
