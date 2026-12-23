//! The one command the web app can call, and what the app tells the web app.
//!
//! | call               | payload    | does                                                                        |
//! | ------------------ | ---------- | --------------------------------------------------------------------------- |
//! | `browser.open`     | `{ url }`  | opens a web or mail link in the member's browser or mail app                 |
//! | `sign-in.take`     |            | `{ code, requestId, newAccount }`, once after a `mymemo://sign-in` link, else null |
//! | `quick-save.link`  |            | the link just copied, when Quick Save may fill it in, else null              |
//! | `quick-save.hide`  |            | hides the Quick Save window                                                  |
//! | `main.show`        | `{ path }` | shows the main window, at `path` when there is one                           |
//! | `settings.open`    |            | opens this app's Settings                                                    |
//!
//! Events (`mymemo:desktop` on `window`, `detail: { type, payload }`): `sign-in` (a code is waiting),
//! `open` (`{ path }`), `quick-save.shown` (`{ link }`: a link just copied, or null).
//!
//! The web app is updated without this app, so an unknown call fails with "unsupported" and a new call or
//! event must be safe to miss. Raise `BRIDGE` when one is added.

use serde_json::{json, Value};
use tauri::{AppHandle, Manager, Url, WebviewWindow};
use tauri_plugin_opener::OpenerExt;

use crate::sign_in::Pending;
use crate::{links, windows};

pub const BRIDGE: u32 = 1;

/// Hand a web or mail link to the system.
pub fn open_outside(app: &AppHandle, url: &Url) -> Result<(), String> {
    if !links::opens_outside(url) {
        return Err("unsupported link".into());
    }
    app.opener().open_url(url.as_str(), None::<&str>).map_err(|e| e.to_string())
}

pub fn emit(window: &WebviewWindow, kind: &str, payload: Value) {
    let detail = json!({ "type": kind, "payload": payload });
    let _ = window.eval(format!("window.dispatchEvent(new CustomEvent('mymemo:desktop', {{ detail: {detail} }}))"));
}

#[tauri::command]
pub fn web_call(app: AppHandle, window: WebviewWindow, kind: String, payload: Value) -> Result<Value, String> {
    // The capability already limits this command to the web app's origin; this is the second lock on the door.
    if !window.url().is_ok_and(|url| links::is_app(&url)) {
        return Err("not allowed here".into());
    }
    let field = |name: &str| payload.get(name).and_then(Value::as_str);
    match kind.as_str() {
        "browser.open" => {
            let url = field("url").and_then(|u| Url::parse(u).ok()).ok_or("a url is needed")?;
            open_outside(&app, &url)?;
        }
        "sign-in.take" => return Ok(serde_json::to_value(app.state::<Pending>().take()).unwrap_or(Value::Null)),
        "quick-save.link" => return Ok(json!(windows::copied_link(&app))),
        "quick-save.hide" => windows::hide_quick_save(&app),
        "main.show" => match field("path") {
            Some(path) => windows::open_in_main(&app, path)?,
            None => windows::show_main(&app),
        },
        "settings.open" => windows::show_settings(&app),
        _ => return Err("unsupported".into()),
    }
    Ok(Value::Null)
}
