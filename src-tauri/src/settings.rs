//! The app's own settings, in `settings.json` in its data folder. They belong to this computer; what belongs
//! to the member (language, theme, plan) lives in the web app.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Serialize;
use serde_json::{Map, Value};

/// Quick Save's shortcut until the member picks another. Neither may type a character: on a Mac ⌥ alone does,
/// and on Windows Ctrl+Alt is AltGr on many European keyboards.
#[cfg(target_os = "macos")]
pub const DEFAULT_SHORTCUT: &str = "Control+Alt+KeyM";
#[cfg(not(target_os = "macos"))]
pub const DEFAULT_SHORTCUT: &str = "Alt+Shift+KeyM";

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Settings {
    /// Quick Save's shortcut; empty when turned off.
    pub shortcut: String,
    /// Start Quick Save with the link on the clipboard. Off on a Mac, where macOS warns the member about an
    /// app that reads the clipboard without a paste.
    pub fill_copied_link: bool,
    /// Look for a new version shortly after starting and once a day (updates.rs).
    pub check_updates: bool,
    /// The main window's zoom.
    pub zoom: f64,
    /// Whether the member was told that closing the window keeps MyMemo running.
    pub told_still_running: bool,
    /// Keys this version doesn't know (a newer one wrote them), written back as they were.
    #[serde(flatten)]
    other: Map<String, Value>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            shortcut: DEFAULT_SHORTCUT.into(),
            fill_copied_link: !cfg!(target_os = "macos"),
            check_updates: true,
            zoom: 1.0,
            told_still_running: false,
            other: Map::new(),
        }
    }
}

pub const ZOOM_STEPS: [f64; 9] = [0.5, 0.67, 0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 2.0];

/// The next zoom step up or down from `zoom`; `None` is back to 100%.
pub fn zoom_step(zoom: f64, up: Option<bool>) -> f64 {
    match up {
        None => 1.0,
        Some(true) => ZOOM_STEPS.into_iter().find(|z| *z > zoom + 0.01).unwrap_or(ZOOM_STEPS[ZOOM_STEPS.len() - 1]),
        Some(false) => ZOOM_STEPS.into_iter().rev().find(|z| *z < zoom - 0.01).unwrap_or(ZOOM_STEPS[0]),
    }
}

/// Key by key: a value of the wrong type loses only that setting.
fn parse(text: &str) -> Settings {
    let mut settings = Settings::default();
    let Ok(Value::Object(mut map)) = serde_json::from_str(text) else { return settings };
    if let Some(Value::String(shortcut)) = map.remove("shortcut") {
        settings.shortcut = shortcut;
    }
    for (key, field) in [
        ("fill_copied_link", &mut settings.fill_copied_link),
        ("check_updates", &mut settings.check_updates),
        ("told_still_running", &mut settings.told_still_running),
    ] {
        if let Some(Value::Bool(on)) = map.remove(key) {
            *field = on;
        }
    }
    if let Some(zoom) = map.remove("zoom").as_ref().and_then(Value::as_f64) {
        settings.zoom = zoom.clamp(ZOOM_STEPS[0], ZOOM_STEPS[ZOOM_STEPS.len() - 1]);
    }
    settings.other = map;
    settings
}

pub struct Store {
    path: PathBuf,
    current: Mutex<Settings>,
}

impl Store {
    pub fn load(path: PathBuf) -> Self {
        let current = std::fs::read_to_string(&path).map(|text| parse(&text)).unwrap_or_default();
        Store { path, current: Mutex::new(current) }
    }

    pub fn get(&self) -> Settings {
        self.current.lock().unwrap().clone()
    }

    /// Change the settings and write them (a temporary file renamed over the old one, so a crash never leaves
    /// half a file); nothing changes if writing fails.
    pub fn save(&self, change: impl FnOnce(&mut Settings)) -> Result<(), String> {
        let mut current = self.current.lock().unwrap();
        let mut next = current.clone();
        change(&mut next);
        if next == *current {
            return Ok(());
        }
        write(&self.path, &next)?;
        *current = next;
        Ok(())
    }
}

fn write(path: &Path, settings: &Settings) -> Result<(), String> {
    let dir = path.parent().ok_or("No settings folder")?;
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let tmp = dir.join(format!(".settings.json.{}.tmp", std::process::id()));
    let text = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    std::fs::write(&tmp, text).and_then(|_| std::fs::rename(&tmp, path)).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        e.to_string()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mistyped_value_loses_only_itself() {
        let set = parse(r#"{ "shortcut": "Alt+KeyQ", "check_updates": "no", "fill_copied_link": false, "zoom": 9 }"#);
        assert_eq!((set.shortcut.as_str(), set.check_updates, set.fill_copied_link), ("Alt+KeyQ", true, false));
        assert_eq!(set.zoom, 2.0);
        assert_eq!(parse("{ not json"), Settings::default());
        assert_eq!(parse("[1]"), Settings::default());
        assert_eq!(parse(r#"{ "shortcut": "" }"#).shortcut, "", "turned off stays off");
    }

    #[test]
    fn saving_keeps_what_a_newer_version_wrote() {
        let dir = std::env::temp_dir().join(format!("mymemo-desktop-{}-settings", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.json");
        std::fs::write(&path, r#"{ "later": { "x": 1 }, "check_updates": false }"#).unwrap();
        let store = Store::load(path.clone());
        store.save(|s| s.told_still_running = true).unwrap();
        let saved: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(saved["later"]["x"], 1);
        assert_eq!((&saved["check_updates"], &saved["told_still_running"]), (&Value::Bool(false), &Value::Bool(true)));
        let names: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.file_name()).collect();
        assert_eq!(names, ["settings.json"], "no temporary file left");
        assert_eq!(Store::load(dir.join("missing.json")).get(), Settings::default());
    }

    #[test]
    fn zoom_moves_between_the_steps() {
        assert_eq!(zoom_step(1.0, Some(true)), 1.1);
        assert_eq!(zoom_step(1.0, Some(false)), 0.9);
        assert_eq!(zoom_step(2.0, Some(true)), 2.0);
        assert_eq!(zoom_step(0.5, Some(false)), 0.5);
        assert_eq!(zoom_step(1.5, None), 1.0);
    }
}
