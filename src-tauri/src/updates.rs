//! Updates: the app asks for the latest release's manifest (`latest.json`, written by the release workflow)
//! shortly after it starts and then once a day, and asks before installing. The signature is checked against
//! the public key in tauri.conf.json, so only a release signed with the project's key can be installed.

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::menu::MenuItem;
use tauri::{AppHandle, Manager, Wry};
use tauri_plugin_dialog::{DialogExt, MessageDialogBuilder, MessageDialogButtons, MessageDialogKind};
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::settings::Store;
use crate::text::{fill, text};
use crate::windows;

const FIRST_CHECK: Duration = Duration::from_secs(60);
const EVERY: Duration = Duration::from_secs(24 * 3600);

/// A network that accepts the request and then goes quiet must not hold a check or an install forever.
const CHECK_TIMEOUT: Duration = Duration::from_secs(30);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
const STALL_TIMEOUT: Duration = Duration::from_secs(60);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(30 * 60);

const DOWNLOAD_PAGE: &str = "https://github.com/MyMemoAI/mymemo-desktop/releases/latest";

#[derive(Default)]
pub struct Updates {
    /// "Check for Updates…" in the menus, "Install MyMemo <version>…" once one is found.
    items: Mutex<Vec<MenuItem<Wry>>>,
    /// The update found last, until it is installed.
    found: Mutex<Option<Update>>,
    /// Set by "Check for Updates…": check now and say what was found.
    check_now: AtomicBool,
    installing: AtomicBool,
}

impl Updates {
    pub fn add_item(&self, item: MenuItem<Wry>) {
        self.items.lock().unwrap().push(item);
    }

    fn label_items(&self, label: &str, enabled: bool) {
        for item in self.items.lock().unwrap().iter() {
            let _ = item.set_text(label);
            let _ = item.set_enabled(enabled);
        }
    }

    pub fn ask_for_check(&self) {
        self.check_now.store(true, Ordering::SeqCst);
    }
}

/// Whether this build can update itself: one without the project's public key can't.
pub fn available(app: &AppHandle) -> bool {
    let key = app.config().plugins.0.get("updater").and_then(|u| u.get("pubkey")).and_then(|k| k.as_str());
    key.is_some_and(|k| !k.is_empty() && k != "UPDATER_PUBLIC_KEY")
}

/// "Check for Updates…", or "Install MyMemo <version>…" once an update was found.
pub fn on_menu_item(app: &AppHandle) {
    let updates = app.state::<Updates>();
    if updates.found.lock().unwrap().is_some() {
        let app = app.clone();
        std::thread::spawn(move || ask_install(&app));
    } else {
        updates.ask_for_check();
    }
}

fn dialog(app: &AppHandle, title: &str, message: &str) -> MessageDialogBuilder<Wry> {
    let builder = app.dialog().message(message).title(title);
    match app.get_webview_window(windows::MAIN).filter(|w| w.is_visible().unwrap_or(false)) {
        Some(window) => builder.parent(&window),
        None => builder,
    }
}

fn check(app: &AppHandle) -> Result<Option<Update>, tauri_plugin_updater::Error> {
    let found = tauri::async_runtime::block_on(async {
        app.updater_builder()
            .timeout(CHECK_TIMEOUT)
            .configure_client(|client| client.connect_timeout(CONNECT_TIMEOUT).read_timeout(STALL_TIMEOUT))
            .build()?
            .check()
            .await
    })?;
    Ok(found.map(|mut update| {
        // The update doesn't keep the check's timeout: give the download its own.
        update.timeout = Some(DOWNLOAD_TIMEOUT);
        update
    }))
}

/// Ask whether to install the update found, and install it if so. Runs on a thread of its own.
fn ask_install(app: &AppHandle) {
    let updates = app.state::<Updates>();
    let Some(update) = updates.found.lock().unwrap().clone() else { return };
    if updates.installing.swap(true, Ordering::SeqCst) {
        return;
    }
    let t = text();
    let notes = summary(update.body.as_deref().unwrap_or(""), 700);
    let mut message = fill(t.update_question, "current", &update.current_version);
    if !notes.is_empty() {
        message = format!("{message}\n\n{}\n{notes}", t.whats_new);
    }
    let yes = dialog(app, &fill(t.update_title, "version", &update.version), &message)
        .buttons(MessageDialogButtons::OkCancelCustom(t.install_and_restart.into(), t.later.into()))
        .blocking_show();
    if yes {
        updates.label_items(t.downloading, false);
        match tauri::async_runtime::block_on(update.download_and_install(|_, _| {}, || {})) {
            // On Windows the installer has already taken over.
            Ok(()) => app.restart(),
            Err(error) => {
                eprintln!("MyMemo: the update didn't install: {error}");
                updates.label_items(&fill(t.install_update, "version", &update.version), true);
                let detail = fill(t.install_failed_detail, "version", &update.version);
                let open = dialog(app, t.install_failed, &format!("{error}\n\n{detail}"))
                    .kind(MessageDialogKind::Warning)
                    .buttons(MessageDialogButtons::OkCancelCustom(t.download_page.into(), t.close.into()))
                    .blocking_show();
                if open {
                    let _ = app.opener().open_url(DOWNLOAD_PAGE, None::<&str>);
                }
            }
        }
    }
    updates.installing.store(false, Ordering::SeqCst);
}

/// The updates thread. An update found is offered once per version: in a dialog when the window is open, else
/// with a notification, and it stays in the menus.
pub fn run(app: AppHandle) {
    let updates = app.state::<Updates>();
    let automatic = available(&app) && !cfg!(debug_assertions);
    let t = text();
    let mut next = Instant::now() + FIRST_CHECK;
    let mut offered: HashSet<String> = HashSet::new();
    loop {
        std::thread::sleep(Duration::from_millis(500));
        let asked = updates.check_now.swap(false, Ordering::SeqCst);
        let due = automatic && Instant::now() >= next && app.state::<Store>().get().check_updates;
        if !(asked || due) || updates.installing.load(Ordering::SeqCst) {
            continue;
        }
        next = Instant::now() + EVERY;
        match check(&app) {
            Ok(Some(update)) => {
                let new = offered.insert(update.version.clone());
                let version = update.version.clone();
                updates.label_items(&fill(t.install_update, "version", &version), true);
                *updates.found.lock().unwrap() = Some(update);
                let open = app.get_webview_window(windows::MAIN).is_some_and(|w| w.is_visible().unwrap_or(false));
                if asked || (new && open) {
                    ask_install(&app);
                } else if new {
                    let title = fill(t.update_title, "version", &version);
                    let _ = app.notification().builder().title(title).body(t.update_notice).show();
                }
            }
            Ok(None) => {
                if asked {
                    let version = app.package_info().version.to_string();
                    dialog(&app, t.up_to_date, &fill(t.up_to_date_detail, "version", &version)).blocking_show();
                }
            }
            Err(error) => {
                eprintln!("MyMemo: couldn't check for updates: {error}");
                if asked {
                    dialog(&app, t.check_failed, t.check_failed_detail).kind(MessageDialogKind::Warning).blocking_show();
                }
            }
        }
    }
}

/// What's new, for the dialog: the changelog's Markdown as plain lines, cut at `max` characters.
fn summary(notes: &str, max: usize) -> String {
    let lines: Vec<String> = notes
        .lines()
        .map(|line| line.trim().trim_start_matches(['-', '*', '#', ' ']).replace("**", "").replace('`', ""))
        .filter(|line| !line.is_empty())
        .map(|line| format!("• {line}"))
        .collect();
    let text = lines.join("\n");
    if text.chars().count() <= max {
        return text;
    }
    let cut: String = text.chars().take(max.saturating_sub(1)).collect();
    format!("{}…", cut.trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_notes_read_as_plain_lines() {
        assert_eq!(summary("### New\n\n- **Quick Save** with `⌃⌥M`.\n- Fixes.\n", 500), "• New\n• Quick Save with ⌃⌥M.\n• Fixes.");
        assert_eq!(summary("- **Quick Save**", 8), "• Quick…");
        assert_eq!(summary("", 100), "");
    }
}
