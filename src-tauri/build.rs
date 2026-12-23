// The web app is a remote origin to Tauri. Declaring the app's commands lets the capability files grant each
// one to exactly the pages that use it: the web app gets `web_call` and nothing else.
fn main() {
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&[
            "web_call",
            "start_info",
            "app_settings",
            "set_shortcut",
            "set_autostart",
            "set_fill_copied_link",
            "set_check_updates",
            "check_for_updates",
        ]),
    ))
    .expect("failed to run tauri-build");
}
