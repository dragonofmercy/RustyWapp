//! Remembers where the main window was. tauri-plugin-window-state only follows windows with a single webview.

use crate::settings::{self, Result};
use tauri::{Manager, Window};
use windows::Win32::Foundation::RECT;
use windows::Win32::UI::WindowsAndMessaging::{GetWindowPlacement, SW_HIDE, SW_SHOWMAXIMIZED, SW_SHOWMINIMIZED, SetWindowPlacement, WINDOWPLACEMENT, WPF_RESTORETOMAXIMIZED};

/// Left, top, right and bottom when not maximized, then whether it is maximized.
type Saved = (i32, i32, i32, i32, bool);

const FILE: &str = "window-placement.json";

pub fn save(window: &Window) {
    if let Err(e) = try_save(window) {
        eprintln!("cannot save the window placement: {e}");
    }
}

fn try_save(window: &Window) -> Result<()> {
    let mut placement = WINDOWPLACEMENT {
        length: size_of::<WINDOWPLACEMENT>() as u32,
        ..Default::default()
    };
    unsafe { GetWindowPlacement(window.hwnd()?, &mut placement)? };
    // The flag only means something when minimized.
    let minimized_from_maximized = placement.showCmd == SW_SHOWMINIMIZED.0 as u32 && placement.flags.contains(WPF_RESTORETOMAXIMIZED);
    // is_maximized: restored as maximized but not shown yet, Windows does not know.
    let maximized = placement.showCmd == SW_SHOWMAXIMIZED.0 as u32 || minimized_from_maximized || window.is_maximized()?;
    let RECT { left, top, right, bottom } = placement.rcNormalPosition;
    settings::write(window.app_handle(), FILE, Some(&serde_json::to_string(&(left, top, right, bottom, maximized))?))
}

/// To call while the window is still hidden. Without a saved placement, the window keeps its default one.
pub fn restore(window: &Window) {
    let Some(saved) = settings::read(window.app_handle(), FILE).and_then(|json| parse(&json)) else {
        return;
    };
    if let Err(e) = try_restore(window, saved) {
        eprintln!("cannot restore the window placement: {e}");
    }
}

fn try_restore(window: &Window, (left, top, right, bottom, maximized): Saved) -> Result<()> {
    // Windows brings it back on screen if its monitor is gone.
    let placement = WINDOWPLACEMENT {
        length: size_of::<WINDOWPLACEMENT>() as u32,
        showCmd: SW_HIDE.0 as u32,
        rcNormalPosition: RECT { left, top, right, bottom },
        ..Default::default()
    };
    let hwnd = window.hwnd()?;
    // Twice: moving to a monitor with another scale resizes the window, the second call sets the saved size.
    for _ in 0..2 {
        unsafe { SetWindowPlacement(hwnd, &placement)? };
    }
    if maximized {
        // Applied when the window is shown.
        window.maximize()?;
    }
    Ok(())
}

fn parse(json: &str) -> Option<Saved> {
    let saved: Saved = serde_json::from_str(json).ok()?;
    (saved.0 < saved.2 && saved.1 < saved.3).then_some(saved)
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn damaged_placement_is_ignored() {
        let saved = (-1200, 40, -100, 900, true);
        assert_eq!(parse(&serde_json::to_string(&saved).unwrap()), Some(saved));
        assert_eq!(parse("[0,0,0,0,false]"), None);
        assert_eq!(parse("[10,10,"), None);
        assert_eq!(parse(""), None);
    }
}
