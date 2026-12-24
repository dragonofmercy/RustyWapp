use crate::lang::{t, t_with};
use crate::{settings, settings_window, updates};
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

/// "Install update X" is only in the menu once an update is found.
struct UpdateOffer {
    menu: Menu<Wry>,
    item: MenuItem<Wry>,
}

struct Items {
    open: MenuItem<Wry>,
    autostart: CheckMenuItem<Wry>,
    minimized: CheckMenuItem<Wry>,
    check: MenuItem<Wry>,
    quit: MenuItem<Wry>,
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "", true, None::<&str>)?;
    // Disabled in debug builds: it would register the debug exe over the installed one.
    let autostart = CheckMenuItem::with_id(app, "autostart", "", !cfg!(debug_assertions), false, None::<&str>)?;
    let minimized = CheckMenuItem::with_id(app, "minimized", "", true, false, None::<&str>)?;
    let check = MenuItem::with_id(app, "check-updates", "", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &PredefinedMenuItem::separator(app)?, &autostart, &minimized, &check, &PredefinedMenuItem::separator(app)?, &quit])?;

    let item = MenuItem::with_id(app, "install-update", "", true, None::<&str>)?;
    app.manage(UpdateOffer { menu: menu.clone(), item });
    app.manage(Items { open, autostart, minimized, check, quit });
    refresh(app);

    TrayIconBuilder::new()
        .icon(app.default_window_icon().cloned().expect("bundle has an icon"))
        .tooltip("RustyWapp")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => show_window(app),
            "autostart" => settings::toggle_autostart(app),
            "minimized" => settings::toggle_start_minimized(app),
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

/// Sets the texts, the checkmarks and the update offer from the real state.
pub fn refresh(app: &AppHandle) {
    let items = app.state::<Items>();
    let _ = items.open.set_text(t("open"));
    let _ = items.autostart.set_text(t("autostart"));
    let _ = items.autostart.set_checked(settings::autostart());
    let _ = items.minimized.set_text(t("minimized"));
    let _ = items.minimized.set_checked(settings::start_minimized(app));
    let _ = items.check.set_text(t("check_updates"));
    let _ = items.quit.set_text(t("quit"));
    if let Some(version) = updates::available(app) {
        let offer = app.state::<UpdateOffer>();
        let _ = offer.item.set_text(t_with("install_update", version));
        if offer.menu.get("install-update").is_none() {
            let _ = offer.menu.prepend(&offer.item);
        }
    }
}

pub fn show_window(app: &AppHandle) {
    if let Some(window) = app.get_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        // The main window is disabled while the settings are open.
        if let Some(settings) = app.get_webview_window(settings_window::LABEL) {
            let _ = settings.set_focus();
            return;
        }
        let _ = window.set_focus();
    }
    // Not the title bar: the user can type at once.
    if let Some(whatsapp) = app.get_webview("main") {
        let _ = whatsapp.set_focus();
    }
}
