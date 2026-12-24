//! Updates from the GitHub releases. Nothing is installed without a click.

use crate::lang::t;
use crate::overlay::{self, Message};
use crate::{notify, titlebar, tray};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tauri::{AppHandle, Manager, async_runtime};
use tauri_plugin_updater::{Update, UpdaterExt};

const CHECK_TIMEOUT: Duration = Duration::from_secs(10);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(10 * 60);
const CHECK_EVERY: Duration = Duration::from_secs(24 * 60 * 60);
/// Started with Windows, the app often runs before the network.
const RETRY_EVERY: Duration = Duration::from_secs(5 * 60);

#[derive(Default)]
struct Updates {
    available: Mutex<Option<Update>>,
    installing: AtomicBool,
}

/// Checks now, then once a day.
pub fn start(app: &AppHandle) {
    app.manage(Updates::default());
    let app = app.clone();
    std::thread::spawn(move || {
        loop {
            let reached = async_runtime::block_on(check(&app, false));
            std::thread::sleep(if reached { CHECK_EVERY } else { RETRY_EVERY });
        }
    });
}

/// Version of the update found, if any.
pub fn available(app: &AppHandle) -> Option<String> {
    // The title bar can ask before start().
    let updates = app.try_state::<Updates>()?;
    updates.available.lock().unwrap().as_ref().map(|update| update.version.clone())
}

/// From the tray: always answers.
pub fn check_now(app: &AppHandle) {
    let app = app.clone();
    async_runtime::spawn(async move { check(&app, true).await });
}

/// Returns whether the server answered.
async fn check(app: &AppHandle, manual: bool) -> bool {
    let updates = app.state::<Updates>();
    if updates.installing.load(Ordering::SeqCst) {
        return true;
    }
    let found = match app.updater_builder().timeout(CHECK_TIMEOUT).build() {
        Ok(updater) => updater.check().await,
        Err(e) => Err(e),
    };
    let reached = found.is_ok();
    match found {
        Ok(Some(mut update)) => {
            // The download would inherit the short timeout of the check.
            update.timeout = Some(DOWNLOAD_TIMEOUT);
            let version = update.version.clone();
            eprintln!("update found: {version}");
            *updates.available.lock().unwrap() = Some(update);
            tray::refresh(app);
            titlebar::refresh(app);
            if manual {
                overlay::show(app, Message::Available(&version));
            }
        }
        Ok(None) if manual => overlay::show(app, Message::Info(t("up_to_date"))),
        Err(e) => {
            eprintln!("cannot check for updates: {e}");
            if manual {
                overlay::show(app, Message::Info(t("update_check_failed")));
            }
        }
        Ok(None) => {}
    }
    reached
}

/// Downloads, checks the signature, then leaves the app to the installer, which starts it again.
pub fn install(app: &AppHandle) {
    let updates = app.state::<Updates>();
    let Some(update) = updates.available.lock().unwrap().clone() else { return };
    if updates.installing.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    async_runtime::spawn(async move {
        if let Err(e) = download_and_install(&app, &update).await {
            eprintln!("cannot install the update: {e}");
            overlay::show(&app, Message::Info(t("update_failed")));
        }
        app.state::<Updates>().installing.store(false, Ordering::SeqCst);
    });
}

async fn download_and_install(app: &AppHandle, update: &Update) -> tauri_plugin_updater::Result<()> {
    overlay::show(app, Message::Downloading(0));
    let (mut received, mut shown) = (0, 0);
    let on_chunk = |chunk: usize, total: Option<u64>| {
        received += chunk as u64;
        let percent = percent(received, total);
        if percent != shown {
            shown = percent;
            overlay::show(app, Message::Downloading(percent));
        }
    };
    let setup = update.download(on_chunk, || {}).await?;
    // Debug builds only rehearse the update: it would install the release and close the app.
    if cfg!(debug_assertions) {
        overlay::show(app, Message::Info("Update downloaded and verified. Not installed: debug build."));
        return Ok(());
    }
    // A successful install ends the process here, without the usual exit event.
    notify::clear(&app.config().identifier);
    update.install(setup)
}

/// 0 while the size is unknown.
fn percent(received: u64, total: Option<u64>) -> u64 {
    total.filter(|t| *t > 0).map_or(0, |t| (received * 100 / t).min(100))
}

#[cfg(test)]
mod tests {
    use super::percent;

    #[test]
    fn download_percentage() {
        assert_eq!(percent(50, Some(200)), 25);
        assert_eq!(percent(300, Some(200)), 100);
        assert_eq!(percent(50, Some(0)), 0);
        assert_eq!(percent(50, None), 0);
    }
}
