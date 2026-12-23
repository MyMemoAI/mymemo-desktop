//! MyMemo for Mac and Windows: the web app (app.mymemo.ai) in a window of its own, an item in the menu bar or
//! notification area that keeps it running, Quick Save with a keyboard shortcut from any app, and sign-in
//! through the browser. What the member sees in the windows is the web app; this program is only the shell.

// A release build on Windows is a windowed program, with no console window of its own.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod bridge;
mod links;
mod settings;
mod sign_in;
mod text;
mod updates;
mod windows;

use std::sync::Mutex;

use serde::Serialize;
use tauri::image::Image;
use tauri::menu::{MenuBuilder, MenuItem, MenuItemBuilder};
#[cfg(target_os = "macos")]
use tauri::menu::{Menu, SubmenuBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Url, Wry};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt as _};
use tauri_plugin_deep_link::DeepLinkExt;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};
use tauri_plugin_opener::OpenerExt;

use crate::settings::{Store, DEFAULT_SHORTCUT};
use crate::text::{text, Text};

/// Started by the computer at sign-in: no window.
const HIDDEN_ARG: &str = "--hidden";
const WEBSITE: &str = "https://mymemo.ai";

// ---- Quick Save's shortcut ----------------------------------------------------------------------------

/// Whether the shortcut works, and the menu items that show it.
#[derive(Default)]
struct ShortcutStatus {
    taken: Mutex<bool>,
    items: Mutex<Vec<MenuItem<Wry>>>,
}

/// Use `shortcut` (empty for none) instead of the one before. Fails when another app has it.
fn use_shortcut(app: &AppHandle, shortcut: &str) -> Result<(), String> {
    let shortcuts = app.global_shortcut();
    let _ = shortcuts.unregister_all();
    let result = match shortcut {
        "" => Ok(()),
        keys => keys.parse::<Shortcut>().map_err(|e| e.to_string()).and_then(|s| shortcuts.register(s).map_err(|e| e.to_string())),
    };
    let status = app.state::<ShortcutStatus>();
    *status.taken.lock().unwrap() = result.is_err();
    let shown = if result.is_ok() && !shortcut.is_empty() { Some(shortcut) } else { None };
    for item in status.items.lock().unwrap().iter() {
        let _ = item.set_accelerator(shown);
    }
    result
}

// ---- Settings' commands -------------------------------------------------------------------------------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AppSettings {
    text: &'static Text,
    mac: bool,
    version: String,
    shortcut: String,
    default_shortcut: &'static str,
    shortcut_taken: bool,
    autostart: bool,
    fill_copied_link: bool,
    check_updates: bool,
    can_update: bool,
}

#[tauri::command]
fn app_settings(app: AppHandle) -> AppSettings {
    let settings = app.state::<Store>().get();
    AppSettings {
        text: text(),
        mac: cfg!(target_os = "macos"),
        version: app.package_info().version.to_string(),
        shortcut: settings.shortcut,
        default_shortcut: DEFAULT_SHORTCUT,
        shortcut_taken: *app.state::<ShortcutStatus>().taken.lock().unwrap(),
        autostart: app.autolaunch().is_enabled().unwrap_or(false),
        fill_copied_link: settings.fill_copied_link,
        check_updates: settings.check_updates,
        can_update: updates::available(&app),
    }
}

/// A shortcut that can't be used isn't kept: the one before stays.
#[tauri::command]
fn set_shortcut(app: AppHandle, shortcut: String) -> Result<(), String> {
    let settings = app.state::<Store>();
    if let Err(error) = use_shortcut(&app, &shortcut) {
        let _ = use_shortcut(&app, &settings.get().shortcut);
        return Err(error);
    }
    settings.save(|s| s.shortcut = shortcut)
}

#[tauri::command]
fn set_autostart(app: AppHandle, enabled: bool) -> Result<(), String> {
    let launcher = app.autolaunch();
    if enabled { launcher.enable() } else { launcher.disable() }.map_err(|e| e.to_string())
}

#[tauri::command]
fn set_fill_copied_link(app: AppHandle, enabled: bool) -> Result<(), String> {
    app.state::<Store>().save(|s| s.fill_copied_link = enabled)
}

#[tauri::command]
fn set_check_updates(app: AppHandle, enabled: bool) -> Result<(), String> {
    app.state::<Store>().save(|s| s.check_updates = enabled)
}

#[tauri::command]
fn check_for_updates(app: AppHandle) {
    app.state::<updates::Updates>().ask_for_check();
}

// ---- links into the app -------------------------------------------------------------------------------

/// `mymemo://…` from the browser. Any of them brings MyMemo to the front.
fn on_links(app: &AppHandle, links: &[Url]) {
    if let Some(sign_in) = links.iter().find_map(sign_in::parse) {
        app.state::<sign_in::Pending>().put(sign_in);
        if let Some(window) = app.get_webview_window(windows::MAIN) {
            bridge::emit(&window, "sign-in", serde_json::Value::Null);
        }
    }
    if links.iter().any(|link| link.scheme() == sign_in::SCHEME) {
        windows::show_main(app);
    }
}

// ---- menus --------------------------------------------------------------------------------------------

fn on_menu(app: &AppHandle, id: &str) {
    match id {
        "open" => windows::show_main(app),
        "quick-save" => windows::toggle_quick_save(app),
        "settings" => windows::show_settings(app),
        "update" => updates::on_menu_item(app),
        "back" => windows::history(app, true),
        "forward" => windows::history(app, false),
        "reload" => windows::reload(app),
        "zoom-in" => windows::zoom(app, Some(true)),
        "zoom-out" => windows::zoom(app, Some(false)),
        "actual-size" => windows::zoom(app, None),
        "website" => {
            let _ = app.opener().open_url(WEBSITE, None::<&str>);
        }
        "quit" => app.exit(0),
        _ => {}
    }
}

/// The Mac menu bar. On Windows the window has none, and the shortcuts are the web view's own.
#[cfg(target_os = "macos")]
fn app_menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let t = text();
    let item = |id: &str, label: &str, keys: &str| MenuItemBuilder::with_id(id, label).accelerator(keys).build(app);
    let update = MenuItemBuilder::with_id("update", t.check_updates).build(app)?;
    app.state::<updates::Updates>().add_item(update.clone());
    let quick_save = MenuItemBuilder::with_id("quick-save", t.quick_save).build(app)?;
    app.state::<ShortcutStatus>().items.lock().unwrap().push(quick_save.clone());
    let own = SubmenuBuilder::new(app, "MyMemo")
        .about(None)
        .item(&update)
        .separator()
        .item(&item("settings", t.settings, "CmdOrCtrl+,")?)
        .separator()
        .services()
        .separator()
        .hide()
        .hide_others()
        .show_all()
        .separator()
        .quit()
        .build()?;
    let file = SubmenuBuilder::new(app, t.file).item(&quick_save).separator().close_window().build()?;
    let edit = SubmenuBuilder::new(app, t.edit).undo().redo().separator().cut().copy().paste().select_all().build()?;
    let view = SubmenuBuilder::new(app, t.view)
        .item(&item("back", t.back, "CmdOrCtrl+[")?)
        .item(&item("forward", t.forward, "CmdOrCtrl+]")?)
        .item(&item("reload", t.reload, "CmdOrCtrl+R")?)
        .separator()
        .item(&item("zoom-in", t.zoom_in, "CmdOrCtrl+=")?)
        .item(&item("zoom-out", t.zoom_out, "CmdOrCtrl+-")?)
        .item(&item("actual-size", t.actual_size, "CmdOrCtrl+0")?)
        .separator()
        .fullscreen()
        .build()?;
    let window = SubmenuBuilder::new(app, t.window).minimize().maximize().separator().bring_all_to_front().build()?;
    let help = SubmenuBuilder::new(app, t.help).text("website", t.help_center).build()?;
    MenuBuilder::new(app).items(&[&own, &file, &edit, &view, &window, &help]).build()
}

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let t = text();
    let quick_save = MenuItemBuilder::with_id("quick-save", t.quick_save).build(app)?;
    app.state::<ShortcutStatus>().items.lock().unwrap().push(quick_save.clone());
    let update = MenuItemBuilder::with_id("update", t.check_updates).build(app)?;
    app.state::<updates::Updates>().add_item(update.clone());
    let menu = MenuBuilder::new(app)
        .text("open", t.open)
        .item(&quick_save)
        .separator()
        .text("settings", t.settings)
        .item(&update)
        .separator()
        .text("quit", t.quit)
        .build()?;
    let mac = cfg!(target_os = "macos");
    let tray = TrayIconBuilder::with_id("main");
    // The "M" alone on a Mac, which the menu bar tints; the app icon in the Windows notification area.
    let tray = if mac {
        tray.icon_templated(Image::from_bytes(include_bytes!("../icons/tray.png"))?)
    } else {
        tray.icon(Image::from_bytes(include_bytes!("../icons/32x32.png"))?)
    };
    tray
        .tooltip("MyMemo")
        .menu(&menu)
        // Windows: a click opens MyMemo and a right click its menu. A Mac shows the menu.
        .show_menu_on_left_click(mac)
        .on_tray_icon_event(|tray, event| {
            let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event else { return };
            if !cfg!(target_os = "macos") {
                windows::show_main(tray.app_handle());
            }
        })
        .on_menu_event(|app, event| on_menu(app, event.id().as_ref()))
        .build(app)?;
    Ok(())
}

// ---- start --------------------------------------------------------------------------------------------

fn main() {
    let builder = tauri::Builder::default()
        .manage(updates::Updates::default())
        .manage(windows::Windows::default())
        .manage(sign_in::Pending::default())
        .manage(ShortcutStatus::default());
    // Starting MyMemo again shows the window of the one already running, which also gets the second one's link.
    #[cfg(not(target_os = "macos"))]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, _, _| windows::show_main(app)));
    let builder = builder
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_window_state::Builder::new().with_filter(|label| label == windows::MAIN).skip_initial_state(windows::MAIN).build())
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![HIDDEN_ARG])))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _, event| {
                    if event.state() == ShortcutState::Pressed {
                        windows::toggle_quick_save(app);
                    }
                })
                .build(),
        )
        .invoke_handler(tauri::generate_handler![
            bridge::web_call,
            windows::start_info,
            app_settings,
            set_shortcut,
            set_autostart,
            set_fill_copied_link,
            set_check_updates,
            check_for_updates
        ]);
    #[cfg(target_os = "macos")]
    let builder = builder.menu(app_menu).on_menu_event(|app, event| on_menu(app, event.id().as_ref()));
    builder
        .setup(|app| {
            let handle = app.handle().clone();
            // Windows: in Local AppData, which isn't copied between computers with a roaming profile.
            let folder = if cfg!(windows) { app.path().app_local_data_dir()? } else { app.path().app_data_dir()? };
            app.manage(Store::load(folder.join("settings.json")));

            // A development build may show another address (links.rs), which then needs the same permission.
            #[cfg(debug_assertions)]
            app.add_capability(
                tauri::ipc::CapabilityBuilder::new("web-app-development")
                    .local(false)
                    .remote(format!("{}*", links::app_url()))
                    .windows([windows::MAIN, "page-*", windows::QUICK_SAVE])
                    .permission("allow-web-call"),
            )?;

            let hidden = std::env::args().any(|arg| arg == HIDDEN_ARG);
            windows::build_main(&handle, !hidden)?;
            build_tray(&handle)?;
            if let Err(error) = use_shortcut(&handle, &app.state::<Store>().get().shortcut) {
                eprintln!("MyMemo: the Quick Save shortcut can't be used: {error}");
            }

            // The installer registers mymemo:// on Windows; this also covers a copy that was moved.
            #[cfg(any(windows, target_os = "linux"))]
            let _ = app.deep_link().register_all();
            if let Ok(Some(links)) = app.deep_link().get_current() {
                on_links(&handle, &links);
            }
            let links_handle = handle.clone();
            app.deep_link().on_open_url(move |event| on_links(&links_handle, &event.urls()));

            std::thread::Builder::new().name("mymemo-updates".into()).spawn(move || updates::run(handle))?;
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building MyMemo")
        .run(|_app, _event| {
            // Clicking the Dock icon brings the window back.
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen { .. } = _event {
                windows::show_main(_app);
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Settings offers these keys (shell/settings.js), so each must be one the system can register.
    #[test]
    fn every_key_settings_offers_can_be_a_shortcut() {
        let page = include_str!("../../shell/settings.js");
        let named = page.split("const KEYS = {").nth(1).unwrap().split("};").next().unwrap();
        let named = named.split(',').filter_map(|entry| entry.split_once(':')).map(|(code, _)| code.trim().to_string());
        let letters = ('A'..='Z').map(|c| format!("Key{c}")).chain((0..10).map(|n| format!("Digit{n}")));
        let others = ["Space", "Enter", "Home", "End", "PageUp", "PageDown", "Insert", "Delete"].map(String::from);
        let all: Vec<_> = named.chain(letters).chain((1..=24).map(|n| format!("F{n}"))).chain(others).collect();
        assert!(all.len() > 75, "{}", all.len());
        for code in all {
            assert!(format!("Control+Alt+Shift+Super+{code}").parse::<Shortcut>().is_ok(), "{code}");
        }
        assert!(DEFAULT_SHORTCUT.parse::<Shortcut>().is_ok());
    }
}
