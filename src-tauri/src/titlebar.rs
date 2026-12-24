//! Our own title bar: a second webview, with a local page, above the WhatsApp one. Its buttons are links caught here.

use crate::{lang, settings, settings_window, updates};
use tauri::webview::{PageLoadEvent, WebviewBuilder};
use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, PhysicalPosition, PhysicalSize, Rect, Theme, WebviewUrl, Window};

pub const LABEL: &str = "titlebar";
/// Logical pixels.
const HEIGHT: f64 = 32.0;

/// Puts the title bar and `whatsapp` in the undecorated `window`.
pub fn build(window: &Window, whatsapp: WebviewBuilder<tauri::Wry>) -> tauri::Result<tauri::Webview> {
    let app = window.app_handle().clone();
    let bar = WebviewBuilder::new(LABEL, WebviewUrl::App("titlebar.html".into()))
        .on_navigation(move |url| {
            let action = url.path().trim_start_matches('/');
            if !matches!(action, "update" | "reload" | "theme" | "settings" | "minimize" | "maximize" | "close") {
                return true;
            }
            // On another thread: this is an event of a webview of the same window.
            let (app, action) = (app.clone(), action.to_owned());
            std::thread::spawn(move || {
                if let Err(e) = run(&app, &action) {
                    eprintln!("title bar: {action} failed: {e}");
                }
            });
            false
        })
        .on_page_load(|webview, page| {
            if page.event() == PageLoadEvent::Finished {
                layout(&webview.window());
                translate(webview.app_handle());
                show_update(webview.app_handle());
            }
        });
    // Placeholder bounds: layout() sets the real ones.
    let (origin, size) = (LogicalPosition::new(0.0, 0.0), LogicalSize::new(100.0, HEIGHT));
    window.add_child(bar, origin, size)?;
    let whatsapp = window.add_child(whatsapp, origin, size)?;
    layout(window);
    // Tauri only adds the resize borders of an undecorated window by itself when it has a single webview. This adds them, on top.
    window.set_resizable(true)?;
    Ok(whatsapp)
}

fn run(app: &AppHandle, action: &str) -> tauri::Result<()> {
    let (Some(window), Some(whatsapp)) = (app.get_window("main"), app.get_webview("main")) else { return Ok(()) };
    match action {
        "update" => updates::install(app),
        "settings" => return settings_window::show(app),
        "reload" => whatsapp.reload()?,
        "theme" => {
            let theme = if window.theme()? == Theme::Dark { Theme::Light } else { Theme::Dark };
            settings::set_theme(app, Some(theme));
        }
        "minimize" => return window.minimize(),
        "maximize" if window.is_maximized()? => window.unmaximize()?,
        "maximize" => window.maximize()?,
        // Hides it or quits: main.rs handles the event.
        _ => return window.close(),
    }
    // The click gave the keyboard to the title bar.
    whatsapp.set_focus()
}

pub fn translate(app: &AppHandle) {
    let Some(bar) = app.get_webview(LABEL) else { return };
    if let Err(e) = bar.eval(lang::script()) {
        eprintln!("cannot translate the title bar: {e}");
    }
}

/// Shows the update button once an update is found.
pub fn show_update(app: &AppHandle) {
    let Some(bar) = app.get_webview(LABEL).filter(|_| updates::available(app).is_some()) else { return };
    // Before the page is loaded, does nothing: the end of the load calls this again.
    if let Err(e) = bar.eval("window.showUpdate?.()") {
        eprintln!("cannot show the update button: {e}");
    }
}

/// Title bar at the top, WhatsApp below. To call each time the window changes size or scale.
pub fn layout(window: &Window) {
    if let Err(e) = try_layout(window) {
        eprintln!("cannot lay out the window: {e}");
    }
}

fn try_layout(window: &Window) -> tauri::Result<()> {
    let size = window.inner_size()?;
    let (Some(bar), Some(whatsapp)) = (window.get_webview(LABEL), window.get_webview("main")) else { return Ok(()) };
    // Minimized.
    if size.height == 0 {
        return Ok(());
    }
    let (top, below) = split(size.height, window.scale_factor()?);
    bar.set_bounds(rect(0, size.width, top))?;
    whatsapp.set_bounds(rect(top, size.width, below))?;
    bar.eval(format!("window.setMaximized?.({})", window.is_maximized()?))
}

fn rect(y: u32, width: u32, height: u32) -> Rect {
    Rect {
        position: PhysicalPosition::new(0, y as i32).into(),
        size: PhysicalSize::new(width, height).into(),
    }
}

/// Heights of the title bar and of what is below, in physical pixels: no gap and no overlap at any scale.
fn split(height: u32, scale: f64) -> (u32, u32) {
    let bar = ((HEIGHT * scale).round() as u32).min(height);
    (bar, height - bar)
}

#[cfg(test)]
mod tests {
    use super::split;

    #[test]
    fn bar_and_page_fill_the_window() {
        assert_eq!(split(800, 1.0), (32, 768));
        assert_eq!(split(1001, 1.25), (40, 961));
        assert_eq!(split(1001, 1.75), (56, 945));
        assert_eq!(split(20, 1.0), (20, 0));
    }
}
