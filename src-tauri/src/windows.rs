//! The windows: the main one, a memo in a window of its own, Quick Save, and Settings.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering};

use serde::Serialize;
use serde_json::json;
use tauri::webview::{DownloadEvent, NewWindowResponse, PageLoadEvent};
use tauri::{AppHandle, LogicalSize, Manager, PhysicalPosition, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent, Wry};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;

use crate::bridge::{self, BRIDGE};
use crate::links::{self, Link};
use crate::settings::{zoom_step, Store};
use crate::text::{text, Text};

pub const MAIN: &str = "main";
pub const QUICK_SAVE: &str = "quick-save";
pub const SETTINGS: &str = "settings";

const QUICK_SAVE_PATH: &str = "/desktop/quick-save";
const QUICK_SAVE_SIZE: LogicalSize<f64> = LogicalSize { width: 540.0, height: 300.0 };

/// WebKit asks about frames too, WebView2 only about the page (links.rs).
const ASKS_ABOUT_FRAMES: bool = !cfg!(windows);

#[derive(Default)]
pub struct Windows {
    pages: AtomicU32,
    /// The main window went to pay or to connect an account in the browser: 1 while it still has the focus,
    /// 2 once it lost it, and then it reloads when the member is back.
    away: AtomicU8,
    /// MyMemo was in use when Quick Save opened, so the focus stays in MyMemo when it closes.
    was_active: AtomicBool,
}

fn platform() -> &'static str {
    if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(windows) {
        "windows"
    } else {
        "linux"
    }
}

fn inject(app: &AppHandle, view: &str) -> String {
    let info = json!({
        "origin": links::app_url().origin().ascii_serialization(),
        "platform": platform(),
        "appVersion": app.package_info().version.to_string(),
        "bridge": BRIDGE,
        "view": view,
    });
    include_str!("inject.js").replace("__INFO__", &info.to_string())
}

/// A window for the web app.
fn web_window<'a>(app: &'a AppHandle, label: &str, view: &str, url: WebviewUrl) -> WebviewWindowBuilder<'a, Wry, AppHandle> {
    let (navigating, opening) = (app.clone(), app.clone());
    let main = label == MAIN;
    WebviewWindowBuilder::new(app, label, url)
        .title("MyMemo")
        .initialization_script(inject(app, view))
        // Files dropped on the page go to the page.
        .disable_drag_drop_handler()
        .zoom_hotkeys_enabled(cfg!(windows))
        .on_navigation(move |url| match links::navigation(url, ASKS_ABOUT_FRAMES) {
            Link::Load => true,
            Link::Browser => {
                let _ = bridge::open_outside(&navigating, url);
                if main && links::returns_to_app(url) {
                    navigating.state::<Windows>().away.store(1, Ordering::SeqCst);
                }
                false
            }
            Link::Block => false,
        })
        .on_new_window(move |url, _| {
            if links::is_app(&url) {
                open_page(&opening, url);
            } else {
                let _ = bridge::open_outside(&opening, &url);
            }
            NewWindowResponse::Deny
        })
        .on_page_load(|window, load| {
            // Where the web view also asks about frames, the page itself can get to another site: hand it over.
            if load.event() == PageLoadEvent::Started && links::leaves_app(load.url()) {
                let _ = bridge::open_outside(window.app_handle(), load.url());
                let _ = window.navigate(links::app_url());
            }
        })
        .on_download(|webview, event| {
            if let DownloadEvent::Finished { path: Some(path), success: true, .. } = event {
                let _ = webview.app_handle().opener().reveal_item_in_dir(path);
            }
            true
        })
}

// ---- the main window ----------------------------------------------------------------------------------

pub fn build_main(app: &AppHandle, visible: bool) -> tauri::Result<()> {
    let window = web_window(app, MAIN, "main", WebviewUrl::App("index.html".into()))
        .inner_size(1280.0, 860.0)
        .min_inner_size(480.0, 480.0)
        .center()
        .visible(false)
        .build()?;
    // The size and place it had last time, unless this is the first.
    use tauri_plugin_window_state::{StateFlags, WindowExt};
    let _ = window.restore_state(StateFlags::SIZE | StateFlags::POSITION | StateFlags::MAXIMIZED);
    let zoom = app.state::<Store>().get().zoom;
    if zoom != 1.0 {
        let _ = window.set_zoom(zoom);
    }
    let handle = app.clone();
    window.on_window_event(move |event| match event {
        // Closing the window keeps MyMemo running.
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            if let Some(window) = handle.get_webview_window(MAIN) {
                let _ = window.hide();
            }
            say_still_running(&handle);
        }
        WindowEvent::Focused(focused) => {
            let away = &handle.state::<Windows>().away;
            if *focused {
                if away.compare_exchange(2, 0, Ordering::SeqCst, Ordering::SeqCst).is_ok() {
                    reload(&handle);
                }
            } else {
                let _ = away.compare_exchange(1, 2, Ordering::SeqCst, Ordering::SeqCst);
            }
        }
        _ => {}
    });
    if visible {
        window.show()?;
        let _ = window.set_focus();
    }
    Ok(())
}

/// Said once, the first time.
fn say_still_running(app: &AppHandle) {
    let settings = app.state::<Store>();
    if settings.get().told_still_running {
        return;
    }
    let _ = settings.save(|s| s.told_still_running = true);
    let t = text();
    let body = if cfg!(target_os = "macos") { t.still_running_mac } else { t.still_running_windows };
    let _ = app.notification().builder().title(t.still_running).body(body).show();
}

pub fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Show `path` of the web app in the main window. The page there routes to it itself, without loading again.
pub fn open_in_main(app: &AppHandle, path: &str) -> Result<(), String> {
    let url = links::in_app(path).ok_or("not a path in the app")?;
    show_main(app);
    let Some(window) = app.get_webview_window(MAIN) else { return Ok(()) };
    if window.url().is_ok_and(|current| links::is_app(&current)) {
        bridge::emit(&window, "open", json!({ "path": path }));
    } else {
        let _ = window.navigate(url);
    }
    Ok(())
}

/// The web view the menu's commands go to: the window in front, else the main one.
fn front(app: &AppHandle) -> Option<WebviewWindow> {
    let windows = app.webview_windows();
    let focused = windows.values().find(|w| w.label() != SETTINGS && w.is_focused().unwrap_or(false)).cloned();
    focused.or_else(|| app.get_webview_window(MAIN))
}

pub fn reload(app: &AppHandle) {
    if let Some(window) = front(app) {
        let _ = window.eval("location.reload()");
    }
}

pub fn history(app: &AppHandle, back: bool) {
    if let Some(window) = front(app) {
        let _ = window.eval(if back { "history.back()" } else { "history.forward()" });
    }
}

pub fn zoom(app: &AppHandle, up: Option<bool>) {
    let settings = app.state::<Store>();
    let zoom = zoom_step(settings.get().zoom, up);
    let _ = settings.save(|s| s.zoom = zoom);
    for (label, window) in app.webview_windows() {
        if label != SETTINGS && label != QUICK_SAVE {
            let _ = window.set_zoom(zoom);
        }
    }
}

// ---- a page in a window of its own --------------------------------------------------------------------

/// A page the web app opens in a new tab, such as a memo from the search results.
fn open_page(app: &AppHandle, url: Url) {
    let app = app.clone();
    // Not from inside the web view's own callback, where building another one can hang on Windows.
    tauri::async_runtime::spawn(async move {
        let label = format!("page-{}", app.state::<Windows>().pages.fetch_add(1, Ordering::SeqCst) + 1);
        let built = web_window(&app, &label, "page", WebviewUrl::External(url))
            .inner_size(1080.0, 800.0)
            .min_inner_size(480.0, 480.0)
            .build();
        match built {
            Ok(window) => {
                let _ = window.set_zoom(app.state::<Store>().get().zoom);
            }
            Err(error) => eprintln!("MyMemo: couldn't open a window: {error}"),
        }
    });
}

// ---- Quick Save ---------------------------------------------------------------------------------------

/// The shortcut, and "Quick Save" in the menus: shows it, or hides it when it is the window in use.
pub fn toggle_quick_save(app: &AppHandle) {
    match app.get_webview_window(QUICK_SAVE) {
        Some(window) if window.is_visible().unwrap_or(false) && window.is_focused().unwrap_or(false) => hide_quick_save(app),
        _ => show_quick_save(app),
    }
}

fn show_quick_save(app: &AppHandle) {
    let active = app.webview_windows().values().any(|w| w.is_focused().unwrap_or(false));
    app.state::<Windows>().was_active.store(active, Ordering::SeqCst);
    let window = match app.get_webview_window(QUICK_SAVE) {
        Some(window) => window,
        // Made on first use and then kept, so it opens at once from then on.
        None => match build_quick_save(app) {
            Ok(window) => window,
            Err(error) => return eprintln!("MyMemo: couldn't open Quick Save: {error}"),
        },
    };
    if !window.is_visible().unwrap_or(false) {
        place(&window);
    }
    let _ = window.show();
    let _ = window.set_focus();
    if window.url().is_ok_and(|url| links::is_app(&url)) {
        bridge::emit(&window, "quick-save.shown", json!({ "link": copied_link(app) }));
    }
}

fn build_quick_save(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    let window = web_window(app, QUICK_SAVE, "quick-save", WebviewUrl::App("index.html".into()))
        .title(text().quick_save)
        .inner_size(QUICK_SAVE_SIZE.width, QUICK_SAVE_SIZE.height)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .always_on_top(true)
        .visible_on_all_workspaces(true)
        .skip_taskbar(true)
        .visible(false)
        .build()?;
    let handle = app.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
            hide_quick_save(&handle);
        }
    });
    Ok(window)
}

/// In the upper part of the screen the pointer is on.
fn place(window: &WebviewWindow) {
    let pointer = window.cursor_position().ok();
    let on_pointer = pointer.and_then(|p| window.monitor_from_point(p.x, p.y).ok().flatten());
    let Some(monitor) = on_pointer.or_else(|| window.primary_monitor().ok().flatten()) else { return };
    let width = QUICK_SAVE_SIZE.width * monitor.scale_factor();
    let (origin, size) = (monitor.position(), monitor.size());
    let x = origin.x + ((f64::from(size.width) - width) / 2.0).max(0.0) as i32;
    let y = origin.y + (f64::from(size.height) * 0.2) as i32;
    let _ = window.set_position(PhysicalPosition::new(x, y));
}

pub fn hide_quick_save(app: &AppHandle) {
    let Some(window) = app.get_webview_window(QUICK_SAVE) else { return };
    let _ = window.hide();
    // Back to the app the member came from. macOS gives the focus to another MyMemo window otherwise.
    #[cfg(target_os = "macos")]
    {
        let others = app.webview_windows().values().any(|w| w.label() != QUICK_SAVE && w.is_visible().unwrap_or(false));
        if !others && !app.state::<Windows>().was_active.load(Ordering::SeqCst) {
            let _ = app.hide();
        }
    }
}

/// The link on the clipboard, when the member wants it filled in. Anything else on it is never looked at further.
pub fn copied_link(app: &AppHandle) -> Option<String> {
    if !app.state::<Store>().get().fill_copied_link {
        return None;
    }
    links::only_link(&app.clipboard().read_text().ok()?)
}

// ---- Settings, and the page a window starts on --------------------------------------------------------

pub fn show_settings(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(SETTINGS) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let built = WebviewWindowBuilder::new(&app, SETTINGS, WebviewUrl::App("settings.html".into()))
            .title(text().settings_title)
            .inner_size(520.0, 470.0)
            .resizable(false)
            .maximizable(false)
            .on_navigation(|url| links::navigation(url, false) == Link::Load && !links::is_app(url))
            .center()
            .build();
        if let Err(error) = built {
            eprintln!("MyMemo: couldn't open Settings: {error}");
        }
    });
}

#[derive(Serialize)]
pub struct StartInfo {
    /// Where the window goes once the web app can be reached.
    url: String,
    /// A small file there, to find out whether it can.
    probe: String,
    text: &'static Text,
}

#[tauri::command]
pub fn start_info(window: WebviewWindow) -> StartInfo {
    let path = if window.label() == QUICK_SAVE { QUICK_SAVE_PATH } else { "/" };
    let at = |path: &str| links::in_app(path).map(String::from).unwrap_or_default();
    StartInfo { url: at(path), probe: at("/favicon.svg"), text: text() }
}
