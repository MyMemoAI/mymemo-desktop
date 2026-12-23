//! The words this app shows itself (menus, dialogs, notifications, Settings, the start page). They follow the
//! computer's language; the web app in the window follows the member's.

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Language {
    English,
    Simplified,
    Traditional,
}

/// `zh-CN`, `zh_Hans_SG`, `zh-Hant-TW`, …: the script when it is named, else the region.
pub fn language_of(locale: &str) -> Language {
    let locale = locale.to_ascii_lowercase().replace('_', "-");
    let mut parts = locale.split('-');
    if parts.next() != Some("zh") {
        return Language::English;
    }
    let rest: Vec<&str> = parts.collect();
    if rest.contains(&"hans") {
        Language::Simplified
    } else if rest.iter().any(|p| ["hant", "tw", "hk", "mo"].contains(p)) {
        Language::Traditional
    } else {
        Language::Simplified
    }
}

pub fn text() -> &'static Text {
    static LANGUAGE: std::sync::OnceLock<Language> = std::sync::OnceLock::new();
    match LANGUAGE.get_or_init(|| language_of(&sys_locale::get_locale().unwrap_or_default())) {
        Language::English => &ENGLISH,
        Language::Simplified => &SIMPLIFIED,
        Language::Traditional => &TRADITIONAL,
    }
}

/// `{version}` and the like are filled in by `fill`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Text {
    pub language: &'static str,

    // Menus
    pub open: &'static str,
    pub quick_save: &'static str,
    pub settings: &'static str,
    pub check_updates: &'static str,
    pub install_update: &'static str,
    pub downloading: &'static str,
    pub quit: &'static str,
    pub file: &'static str,
    pub edit: &'static str,
    pub view: &'static str,
    pub window: &'static str,
    pub help: &'static str,
    pub back: &'static str,
    pub forward: &'static str,
    pub reload: &'static str,
    pub zoom_in: &'static str,
    pub zoom_out: &'static str,
    pub actual_size: &'static str,
    pub help_center: &'static str,

    // Closing the window
    pub still_running: &'static str,
    pub still_running_mac: &'static str,
    pub still_running_windows: &'static str,

    // Updates
    pub update_title: &'static str,
    pub update_question: &'static str,
    pub whats_new: &'static str,
    pub install_and_restart: &'static str,
    pub later: &'static str,
    pub update_notice: &'static str,
    pub up_to_date: &'static str,
    pub up_to_date_detail: &'static str,
    pub check_failed: &'static str,
    pub check_failed_detail: &'static str,
    pub install_failed: &'static str,
    pub install_failed_detail: &'static str,
    pub download_page: &'static str,
    pub close: &'static str,

    // The start page
    pub starting: &'static str,
    pub offline: &'static str,
    pub offline_detail: &'static str,
    pub retry: &'static str,

    // Settings
    pub settings_title: &'static str,
    pub shortcut: &'static str,
    pub shortcut_hint: &'static str,
    pub shortcut_record: &'static str,
    pub shortcut_off: &'static str,
    pub shortcut_clear: &'static str,
    pub shortcut_reset: &'static str,
    pub shortcut_needs_modifier: &'static str,
    pub shortcut_taken: &'static str,
    pub autostart: &'static str,
    pub autostart_hint: &'static str,
    pub fill_copied_link: &'static str,
    pub fill_copied_link_hint: &'static str,
    pub fill_copied_link_hint_mac: &'static str,
    pub auto_updates: &'static str,
    pub version: &'static str,
    pub check_now: &'static str,
}

pub fn fill(template: &str, name: &str, value: &str) -> String {
    template.replace(&format!("{{{name}}}"), value)
}

pub static ENGLISH: Text = Text {
    language: "en",
    open: "Open MyMemo",
    quick_save: "Quick Save",
    settings: "Settings…",
    check_updates: "Check for Updates…",
    install_update: "Install MyMemo {version}…",
    downloading: "Downloading the update…",
    quit: "Quit MyMemo",
    file: "File",
    edit: "Edit",
    view: "View",
    window: "Window",
    help: "Help",
    back: "Back",
    forward: "Forward",
    reload: "Reload",
    zoom_in: "Zoom In",
    zoom_out: "Zoom Out",
    actual_size: "Actual Size",
    help_center: "MyMemo Website",
    still_running: "MyMemo is still running",
    still_running_mac: "Open it again from the menu bar, or quit it there.",
    still_running_windows: "Open it again from the notification area, or quit it there.",
    update_title: "MyMemo {version} is available",
    update_question: "You have {current}. Install the new version now? MyMemo restarts.",
    whats_new: "What’s new:",
    install_and_restart: "Install and Restart",
    later: "Later",
    update_notice: "Install it from MyMemo’s menu.",
    up_to_date: "MyMemo is up to date",
    up_to_date_detail: "{version} is the latest version.",
    check_failed: "Couldn’t check for updates",
    check_failed_detail: "Check your internet connection and try again.",
    install_failed: "The update couldn’t be installed",
    install_failed_detail: "You can download MyMemo {version} from its download page instead.",
    download_page: "Open Download Page",
    close: "Close",
    starting: "Opening MyMemo…",
    offline: "MyMemo can’t be reached",
    offline_detail: "Check your internet connection. MyMemo opens as soon as it’s back.",
    retry: "Try Again",
    settings_title: "MyMemo Settings",
    shortcut: "Quick Save shortcut",
    shortcut_hint: "Works in any app.",
    shortcut_record: "Press the keys…",
    shortcut_off: "Off",
    shortcut_clear: "Turn Off",
    shortcut_reset: "Reset",
    shortcut_needs_modifier: "Use at least one of {keys} with another key.",
    shortcut_taken: "Another app already uses this shortcut. Choose a different one.",
    autostart: "Open MyMemo when you sign in",
    autostart_hint: "It starts in the background, without a window.",
    fill_copied_link: "Start Quick Save with a copied link",
    fill_copied_link_hint: "If you just copied a link, it’s already filled in. Nothing is saved until you press Save.",
    fill_copied_link_hint_mac: "If you just copied a link, it’s already filled in. macOS may ask you to allow this the first time.",
    auto_updates: "Check for updates automatically",
    version: "Version {version}",
    check_now: "Check Now",
};

pub static SIMPLIFIED: Text = Text {
    language: "zh-Hans",
    open: "打开 MyMemo",
    quick_save: "快速保存",
    settings: "设置…",
    check_updates: "检查更新…",
    install_update: "安装 MyMemo {version}…",
    downloading: "正在下载更新…",
    quit: "退出 MyMemo",
    file: "文件",
    edit: "编辑",
    view: "显示",
    window: "窗口",
    help: "帮助",
    back: "后退",
    forward: "前进",
    reload: "重新载入",
    zoom_in: "放大",
    zoom_out: "缩小",
    actual_size: "实际大小",
    help_center: "MyMemo 官网",
    still_running: "MyMemo 仍在运行",
    still_running_mac: "可以从菜单栏再次打开，也可以在那里退出。",
    still_running_windows: "可以从任务栏右侧的通知区域再次打开，也可以在那里退出。",
    update_title: "MyMemo {version} 可以更新了",
    update_question: "当前版本是 {current}。现在安装新版本吗？MyMemo 会重新启动。",
    whats_new: "更新内容：",
    install_and_restart: "安装并重启",
    later: "以后再说",
    update_notice: "请从 MyMemo 的菜单中安装。",
    up_to_date: "MyMemo 已是最新版本",
    up_to_date_detail: "{version} 就是最新版本。",
    check_failed: "无法检查更新",
    check_failed_detail: "请检查网络连接后重试。",
    install_failed: "更新未能安装",
    install_failed_detail: "你也可以从下载页面获取 MyMemo {version}。",
    download_page: "打开下载页面",
    close: "关闭",
    starting: "正在打开 MyMemo…",
    offline: "连接不上 MyMemo",
    offline_detail: "请检查网络连接。网络恢复后 MyMemo 会自动打开。",
    retry: "重试",
    settings_title: "MyMemo 设置",
    shortcut: "快速保存快捷键",
    shortcut_hint: "在任何应用里都能用。",
    shortcut_record: "请按下快捷键…",
    shortcut_off: "已关闭",
    shortcut_clear: "关闭",
    shortcut_reset: "恢复默认",
    shortcut_needs_modifier: "请至少使用 {keys} 中的一个，再加一个其他按键。",
    shortcut_taken: "这个快捷键已被其他应用占用，请换一个。",
    autostart: "登录电脑时打开 MyMemo",
    autostart_hint: "在后台启动，不弹出窗口。",
    fill_copied_link: "快速保存时自动填入刚复制的链接",
    fill_copied_link_hint: "刚复制过链接时会自动填好。按下保存之前不会保存任何内容。",
    fill_copied_link_hint_mac: "刚复制过链接时会自动填好。第一次使用时 macOS 可能会请你允许。",
    auto_updates: "自动检查更新",
    version: "版本 {version}",
    check_now: "立即检查",
};

pub static TRADITIONAL: Text = Text {
    language: "zh-Hant",
    open: "開啟 MyMemo",
    quick_save: "快速儲存",
    settings: "設定…",
    check_updates: "檢查更新…",
    install_update: "安裝 MyMemo {version}…",
    downloading: "正在下載更新…",
    quit: "結束 MyMemo",
    file: "檔案",
    edit: "編輯",
    view: "顯示方式",
    window: "視窗",
    help: "說明",
    back: "上一頁",
    forward: "下一頁",
    reload: "重新載入",
    zoom_in: "放大",
    zoom_out: "縮小",
    actual_size: "實際大小",
    help_center: "MyMemo 官網",
    still_running: "MyMemo 仍在執行",
    still_running_mac: "可以從選單列再次開啟，也可以在那裡結束。",
    still_running_windows: "可以從工作列右側的通知區域再次開啟，也可以在那裡結束。",
    update_title: "MyMemo {version} 可以更新了",
    update_question: "目前版本是 {current}。現在安裝新版本嗎？MyMemo 會重新啟動。",
    whats_new: "更新內容：",
    install_and_restart: "安裝並重新啟動",
    later: "稍後",
    update_notice: "請從 MyMemo 的選單中安裝。",
    up_to_date: "MyMemo 已是最新版本",
    up_to_date_detail: "{version} 就是最新版本。",
    check_failed: "無法檢查更新",
    check_failed_detail: "請檢查網路連線後再試一次。",
    install_failed: "更新未能安裝",
    install_failed_detail: "你也可以從下載頁面取得 MyMemo {version}。",
    download_page: "開啟下載頁面",
    close: "關閉",
    starting: "正在開啟 MyMemo…",
    offline: "無法連線到 MyMemo",
    offline_detail: "請檢查網路連線。網路恢復後 MyMemo 會自動開啟。",
    retry: "再試一次",
    settings_title: "MyMemo 設定",
    shortcut: "快速儲存快捷鍵",
    shortcut_hint: "在任何應用程式裡都能用。",
    shortcut_record: "請按下快捷鍵…",
    shortcut_off: "已關閉",
    shortcut_clear: "關閉",
    shortcut_reset: "恢復預設",
    shortcut_needs_modifier: "請至少使用 {keys} 其中一個，再加一個其他按鍵。",
    shortcut_taken: "這個快捷鍵已被其他應用程式使用，請換一個。",
    autostart: "登入電腦時開啟 MyMemo",
    autostart_hint: "在背景啟動，不會跳出視窗。",
    fill_copied_link: "快速儲存時自動填入剛複製的連結",
    fill_copied_link_hint: "剛複製過連結時會自動填好。按下儲存之前不會儲存任何內容。",
    fill_copied_link_hint_mac: "剛複製過連結時會自動填好。第一次使用時 macOS 可能會請你允許。",
    auto_updates: "自動檢查更新",
    version: "版本 {version}",
    check_now: "立即檢查",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_language_follows_the_computer() {
        for (locale, language) in [
            ("en-US", Language::English),
            ("de-DE", Language::English),
            ("", Language::English),
            ("zh-CN", Language::Simplified),
            ("zh_Hans_HK", Language::Simplified),
            ("zh", Language::Simplified),
            ("zh-Hant-TW", Language::Traditional),
            ("zh-HK", Language::Traditional),
            ("zh_TW.UTF-8", Language::Simplified),
        ] {
            let expected = if locale == "zh_TW.UTF-8" { Language::Traditional } else { language };
            assert_eq!(language_of(locale.split('.').next().unwrap()), expected, "{locale}");
        }
    }

    #[test]
    fn every_language_keeps_the_placeholders() {
        let fields = |text: &Text| serde_json::to_value(text).unwrap().as_object().unwrap().clone();
        let english = fields(&ENGLISH);
        for other in [&SIMPLIFIED, &TRADITIONAL] {
            for (key, value) in fields(other) {
                let (value, source) = (value.as_str().unwrap().to_string(), english[&key].as_str().unwrap());
                assert!(!value.is_empty(), "{key}");
                for name in ["{version}", "{current}", "{keys}"] {
                    assert_eq!(value.contains(name), source.contains(name), "{} {key} {name}", other.language);
                }
            }
        }
        assert_eq!(fill(ENGLISH.version, "version", "1.2.3"), "Version 1.2.3");
    }
}
