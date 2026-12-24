//! Shows the page's web notifications as Windows toasts and reports clicks back to the page, which opens the conversation.
//! Also asks where to save each download and announces its end: WebView2 shows nothing by itself.

use crate::tray;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::Path;
use tauri::{AppHandle, Manager, Url, WebviewWindow};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::{DownloadStartingEventHandler, NotificationCloseRequestedEventHandler, NotificationReceivedEventHandler, SetPermissionStateCompletedHandler, StateChangedEventHandler, take_pwstr};
use windows::Data::Xml::Dom::XmlDocument;
use windows::Foundation::TypedEventHandler;
use windows::UI::Notifications::{ToastDismissalReason, ToastNotification, ToastNotificationManager, ToastNotifier};
use windows::core::{BOOL, HSTRING, Interface, PWSTR, Result, w};

struct Shown {
    web: ICoreWebView2Notification,
    web_tag: String,
    toast: ToastNotification,
    notifier: ToastNotifier,
}

thread_local! {
    // Main thread only: WebView2 objects must not leave it. Holding the toast also keeps its Activated event alive.
    static SHOWN: RefCell<HashMap<u32, Shown>> = RefCell::default();
    // Downloads on hold while their "save as" dialog is open.
    static PENDING: RefCell<HashMap<u32, (ICoreWebView2DownloadStartingEventArgs, ICoreWebView2Deferral)>> = RefCell::default();
    static NEXT_ID: Cell<u32> = const { Cell::new(0) };
}

pub fn attach(window: &WebviewWindow) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let app = window.app_handle().clone();
    register_aumid(&app)?;
    window.with_webview(move |webview| {
        if let Err(e) = unsafe { listen(app, &webview.controller()) } {
            eprintln!("cannot listen to web notifications: {e}");
        }
    })?;
    Ok(())
}

/// Windows drops toasts from an unknown app id: declares ours, with its name and icon.
fn register_aumid(app: &AppHandle) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let dir = app.path().app_config_dir()?;
    std::fs::create_dir_all(&dir)?;
    let icon = dir.join("icon.png");
    std::fs::write(&icon, include_bytes!("../icons/128x128.png"))?;
    let key = windows_registry::CURRENT_USER.create(format!(r"Software\Classes\AppUserModelId\{}", app.config().identifier))?;
    key.set_string("DisplayName", "RustyWapp")?;
    key.set_string("IconUri", icon.to_string_lossy())?;
    Ok(())
}

unsafe fn listen(app: AppHandle, controller: &ICoreWebView2Controller) -> Result<()> {
    unsafe {
        let core = controller.CoreWebView2()?;
        // Granted up front: no permission prompt.
        let granted = SetPermissionStateCompletedHandler::create(Box::new(|result| result));
        core.cast::<ICoreWebView2_13>()?
            .Profile()?
            .cast::<ICoreWebView2Profile4>()?
            .SetPermissionState(COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS, w!("https://web.whatsapp.com"), COREWEBVIEW2_PERMISSION_STATE_ALLOW, &granted)?;
        let handle = app.clone();
        let starting = DownloadStartingEventHandler::create(Box::new(move |_, args| match args {
            Some(args) => ask_destination(&handle, args),
            None => Ok(()),
        }));
        core.cast::<ICoreWebView2_4>()?.add_DownloadStarting(&starting, &mut 0)?;
        let received = NotificationReceivedEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                // On failure the event stays unhandled and WebView2 shows the notification itself.
                match show(&app, args.Notification()?) {
                    Ok(()) => args.SetHandled(true)?,
                    Err(e) => eprintln!("cannot show toast: {e}"),
                }
            }
            Ok(())
        }));
        core.cast::<ICoreWebView2_24>()?.add_NotificationReceived(&received, &mut 0)
    }
}

fn next_id() -> u32 {
    NEXT_ID.replace(NEXT_ID.get().wrapping_add(1))
}

unsafe fn show(app: &AppHandle, web: ICoreWebView2Notification) -> Result<()> {
    let (mut title, mut body, mut tag, mut silent) = (PWSTR::null(), PWSTR::null(), PWSTR::null(), BOOL::default());
    unsafe {
        web.Title(&mut title)?;
        web.Body(&mut body)?;
        web.Tag(&mut tag)?;
        web.IsSilent(&mut silent)?;
    }
    let web_tag = take_pwstr(tag);
    let id = next_id();

    let doc = XmlDocument::new()?;
    doc.LoadXml(&HSTRING::from(toast_xml(&take_pwstr(title), &take_pwstr(body), silent.as_bool())))?;
    let toast = ToastNotification::CreateToastNotification(&doc)?;
    // Toast events come on another thread.
    let handle = app.clone();
    toast.Activated(&TypedEventHandler::new(move |_, _| {
        let app = handle.clone();
        let _ = handle.run_on_main_thread(move || {
            tray::show_window(&app);
            if let Some(shown) = take(id) {
                let _ = unsafe { shown.web.ReportClicked() };
            }
        });
        Ok(())
    }))?;
    let handle = app.clone();
    toast.Dismissed(&TypedEventHandler::new(move |_, args: windows::core::Ref<windows::UI::Notifications::ToastDismissedEventArgs>| {
        // A timed out toast moves to the notification center, where it can still be clicked.
        if args.ok()?.Reason()? == ToastDismissalReason::UserCanceled {
            let _ = handle.run_on_main_thread(move || close(id));
        }
        Ok(())
    }))?;
    // The page closes its notification, e.g. once the message is read on the phone.
    let closed = NotificationCloseRequestedEventHandler::create(Box::new(move |_, _| {
        close(id);
        Ok(())
    }));
    unsafe { web.add_CloseRequested(&closed, &mut 0)? };

    // Same web tag: the new notification replaces the old one.
    let replaced = SHOWN.with_borrow(|s| s.iter().find(|(_, old)| !web_tag.is_empty() && old.web_tag == web_tag).map(|(id, _)| *id));
    if let Some(old) = replaced {
        close(old);
    }
    let notifier = ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(&app.config().identifier))?;
    notifier.Show(&toast)?;
    let _ = unsafe { web.ReportShown() };
    SHOWN.with_borrow_mut(|s| s.insert(id, Shown { web, web_tag, toast, notifier }));
    Ok(())
}

/// Holds the download and asks where to save it, on another thread: a modal dialog inside a WebView2 event would deadlock.
unsafe fn ask_destination(app: &AppHandle, args: ICoreWebView2DownloadStartingEventArgs) -> Result<()> {
    let mut path = PWSTR::null();
    let deferral = unsafe {
        args.ResultFilePath(&mut path)?;
        args.SetHandled(true)?;
        args.GetDeferral()?
    };
    let path = take_pwstr(path);
    let path = Path::new(&path);
    // No start folder: Windows opens the dialog in the last one used.
    let mut dialog = rfd::FileDialog::new().set_file_name(path.file_name().unwrap_or_default().to_string_lossy());
    // The filter also puts the extension back when the typed name has none.
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        dialog = dialog.add_filter(ext.to_uppercase(), &[ext]);
    }
    if let Some(window) = app.get_webview_window("main") {
        dialog = dialog.set_parent(&window);
    }
    let id = next_id();
    PENDING.with_borrow_mut(|p| p.insert(id, (args, deferral)));
    let app = app.clone();
    std::thread::spawn(move || {
        let chosen = dialog.save_file();
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || {
            if let Some((args, deferral)) = PENDING.with_borrow_mut(|p| p.remove(&id)) {
                if let Err(e) = unsafe { start_download(&handle, &args, chosen.as_deref()) } {
                    eprintln!("cannot start download: {e}");
                    // Never saved somewhere the user did not choose.
                    let _ = unsafe { args.SetCancel(true) };
                }
                let _ = unsafe { deferral.Complete() };
            }
        });
    });
    Ok(())
}

/// `path` is None when the dialog was cancelled.
unsafe fn start_download(app: &AppHandle, args: &ICoreWebView2DownloadStartingEventArgs, path: Option<&Path>) -> Result<()> {
    let Some(path) = path else {
        return unsafe { args.SetCancel(true) };
    };
    let aumid = app.config().identifier.clone();
    let changed = StateChangedEventHandler::create(Box::new(move |download, _| {
        if let Some(download) = download
            && let Err(e) = unsafe { announce_download(&aumid, &download) }
        {
            eprintln!("cannot announce download: {e}");
        }
        Ok(())
    }));
    unsafe {
        args.SetResultFilePath(&HSTRING::from(path))?;
        args.DownloadOperation()?.add_StateChanged(&changed, &mut 0)
    }
}

unsafe fn announce_download(aumid: &str, download: &ICoreWebView2DownloadOperation) -> Result<()> {
    let (mut state, mut reason, mut path) = (COREWEBVIEW2_DOWNLOAD_STATE::default(), COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON::default(), PWSTR::null());
    unsafe {
        download.State(&mut state)?;
        download.InterruptReason(&mut reason)?;
        download.ResultFilePath(&mut path)?;
    }
    let path = take_pwstr(path);
    let title = match state {
        COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED => "Téléchargement terminé",
        COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED if reason != COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_CANCELED => "Échec du téléchargement",
        _ => return Ok(()),
    };
    let doc = XmlDocument::new()?;
    doc.LoadXml(&HSTRING::from(download_xml(title, Path::new(&path))))?;
    let toast = ToastNotification::CreateToastNotification(&doc)?;
    ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(aumid))?.Show(&toast)
}

fn take(id: u32) -> Option<Shown> {
    SHOWN.with_borrow_mut(|s| s.remove(&id))
}

fn close(id: u32) {
    if let Some(shown) = take(id) {
        let _ = shown.notifier.Hide(&shown.toast);
        let _ = unsafe { shown.web.ReportClosed() };
    }
}

/// On exit: a toast left in the notification center could no longer open its conversation.
pub fn clear(aumid: &str) {
    if let Err(e) = ToastNotificationManager::History().and_then(|h| h.ClearWithId(&HSTRING::from(aumid))) {
        eprintln!("cannot clear toasts: {e}");
    }
}

/// Message text comes from other people: escaped, and stripped of the control characters XML forbids.
fn escape(text: &str) -> String {
    let text: String = text.chars().filter(|c| !c.is_control() || matches!(c, '\n' | '\t')).collect();
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn toast_xml(title: &str, body: &str, silent: bool) -> String {
    format!(
        "<toast><visual><binding template=\"ToastGeneric\"><text>{}</text><text>{}</text></binding></visual><audio silent=\"{silent}\"/></toast>",
        escape(title),
        escape(body)
    )
}

/// A click opens the folder, never the file: it comes from someone else and may be a program.
fn download_xml(title: &str, path: &Path) -> String {
    let folder = path.parent().and_then(|dir| Url::from_directory_path(dir).ok()).map(String::from).unwrap_or_default();
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    format!(
        "<toast activationType=\"protocol\" launch=\"{}\"><visual><binding template=\"ToastGeneric\"><text>{title}</text><text>{}</text></binding></visual></toast>",
        escape(&folder),
        escape(&name)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hostile_message_text_stays_text() {
        let doc = XmlDocument::new().unwrap();
        doc.LoadXml(&HSTRING::from(toast_xml("Alice & <Bob>", "</text><actions/>\u{1} \"ok\" 👍\nline 2", true))).unwrap();
        let texts = doc.GetElementsByTagName(&HSTRING::from("text")).unwrap();
        assert_eq!(texts.Length().unwrap(), 2);
        assert_eq!(texts.Item(0).unwrap().InnerText().unwrap(), "Alice & <Bob>");
        assert_eq!(texts.Item(1).unwrap().InnerText().unwrap(), "</text><actions/> \"ok\" 👍\nline 2");
        assert_eq!(doc.GetElementsByTagName(&HSTRING::from("actions")).unwrap().Length().unwrap(), 0);
    }

    #[test]
    fn download_toast_opens_the_folder() {
        let doc = XmlDocument::new().unwrap();
        doc.LoadXml(&HSTRING::from(download_xml("Done", Path::new(r"C:\Temp\A & B\tom & zoé.exe")))).unwrap();
        let toast = doc.DocumentElement().unwrap();
        assert_eq!(toast.GetAttribute(&HSTRING::from("launch")).unwrap(), "file:///C:/Temp/A%20&%20B/");
        assert_eq!(doc.GetElementsByTagName(&HSTRING::from("text")).unwrap().Item(1).unwrap().InnerText().unwrap(), "tom & zoé.exe");
    }
}
