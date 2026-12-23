//! Which pages load in MyMemo's windows and which open in the browser.

use tauri::Url;

/// The web app. A development build may point somewhere else (`MYMEMO_APP_URL=http://localhost:3050`).
const APP: &str = "https://app.mymemo.ai";

pub fn app_url() -> Url {
    let url = if cfg!(debug_assertions) { std::env::var("MYMEMO_APP_URL").ok() } else { None };
    url.and_then(|u| Url::parse(&u).ok()).unwrap_or_else(|| Url::parse(APP).expect("a URL"))
}

/// `path` on the web app, for a path that is one: never another site's address.
pub fn in_app(path: &str) -> Option<Url> {
    if !path.starts_with('/') {
        return None;
    }
    let url = app_url().join(path).ok()?;
    is_app(&url).then_some(url)
}

pub fn is_app(url: &Url) -> bool {
    url.origin() == app_url().origin()
}

/// The pages bundled with the app: `tauri://localhost`, or `http://tauri.localhost` on Windows.
fn is_bundled(url: &Url) -> bool {
    match url.scheme() {
        "tauri" => url.host_str() == Some("localhost"),
        "http" | "https" => url.host_str() == Some("tauri.localhost"),
        _ => false,
    }
}

/// Sites the web app sends the whole page to and that belong in the browser, where the member's cards,
/// passwords and passkeys are. None of them can be shown in a frame, so a request for one is always the page.
const BROWSER_PAGES: [&str; 3] = ["checkout.stripe.com", "billing.stripe.com", "accounts.google.com"];

/// The web app went to one of the sites above and is waiting for the member to come back: it is reloaded when
/// its window is used again, so a new plan or a connected Google Drive shows.
pub fn returns_to_app(url: &Url) -> bool {
    url.host_str().is_some_and(|host| BROWSER_PAGES.contains(&host))
}

#[derive(Debug, PartialEq)]
pub enum Link {
    /// Load it in the window.
    Load,
    /// Open it in the browser or the mail app.
    Browser,
    /// Neither: file:, javascript:, other apps' links.
    Block,
}

/// Links that may leave the app.
pub fn opens_outside(url: &Url) -> bool {
    matches!(url.scheme(), "http" | "https" | "mailto")
}

/// Where a navigation goes. `frames`: the web view also asks about the frames in the page, without saying
/// which it is (WebKit does, WebView2 asks about the page only). There another site has to be let through
/// here, or embedded videos would open in the browser; `leaves_app` catches the page itself going to one.
pub fn navigation(url: &Url, frames: bool) -> Link {
    if is_app(url) || is_bundled(url) || matches!(url.scheme(), "about" | "blob") {
        return Link::Load;
    }
    if !opens_outside(url) {
        return if frames && url.scheme() == "data" { Link::Load } else { Link::Block };
    }
    if frames && url.scheme() != "mailto" && !returns_to_app(url) {
        return Link::Load;
    }
    Link::Browser
}

/// The page itself (not a frame in it) started loading `url`: does it belong in the browser instead?
pub fn leaves_app(url: &Url) -> bool {
    matches!(url.scheme(), "http" | "https") && !is_app(url) && !is_bundled(url)
}

/// The one link in `text`, when a link is all it is.
pub fn only_link(text: &str) -> Option<String> {
    let text = text.trim();
    if text.is_empty() || text.len() > 2048 || text.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return None;
    }
    let url = Url::parse(text).ok()?;
    (matches!(url.scheme(), "http" | "https") && url.host_str().is_some_and(|h| h.contains('.'))).then(|| text.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(text: &str) -> Url {
        Url::parse(text).unwrap()
    }

    #[test]
    fn the_web_app_and_the_bundled_pages_load() {
        for frames in [true, false] {
            for own in [
                "https://app.mymemo.ai/",
                "https://app.mymemo.ai/detail/1/2?x=y#z",
                "tauri://localhost/index.html",
                "http://tauri.localhost/settings.html",
                "about:blank",
                "blob:https://app.mymemo.ai/0b1c",
            ] {
                assert_eq!(navigation(&url(own), frames), Link::Load, "{own}");
                assert!(!leaves_app(&url(own)), "{own}");
            }
        }
    }

    #[test]
    fn other_sites_open_in_the_browser() {
        for site in ["https://example.com/a", "http://app.mymemo.ai/", "https://app.mymemo.ai.evil.com/", "https://auth.mymemo.ai/authorize"] {
            assert_eq!(navigation(&url(site), false), Link::Browser, "{site}");
            assert_eq!(navigation(&url(site), true), Link::Load, "it may be a frame: {site}");
            assert!(leaves_app(&url(site)), "{site}");
        }
        for page in ["https://checkout.stripe.com/c/pay/cs_1", "https://billing.stripe.com/p/1", "https://accounts.google.com/o/oauth2/v2/auth"] {
            assert_eq!(navigation(&url(page), true), Link::Browser, "{page}");
            assert!(returns_to_app(&url(page)));
        }
        assert_eq!(navigation(&url("mailto:support@mymemo.ai"), true), Link::Browser);
        assert!(!returns_to_app(&url("https://example.com/")));
    }

    #[test]
    fn nothing_else_does() {
        for frames in [true, false] {
            for bad in ["file:///etc/passwd", "javascript:alert(1)", "ms-settings:privacy", "mymemo://sign-in", "tauri://elsewhere/"] {
                assert_eq!(navigation(&url(bad), frames), Link::Block, "{bad}");
            }
        }
        assert_eq!(navigation(&url("data:text/html,hi"), false), Link::Block);
    }

    #[test]
    fn a_path_stays_in_the_app() {
        assert_eq!(in_app("/detail/1/2?a=b").unwrap().as_str(), "https://app.mymemo.ai/detail/1/2?a=b");
        for bad in ["//evil.com/", "https://evil.com/", "detail/1", "", "/\\evil.com/"] {
            assert_eq!(in_app(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_copied_link_is_a_link_and_nothing_more() {
        assert_eq!(only_link("  https://example.com/a?b=c\n").as_deref(), Some("https://example.com/a?b=c"));
        for not in ["see https://example.com", "https://a.com https://b.com", "example.com", "http://localhost/", "ftp://a.com/x", "hunter2", ""] {
            assert_eq!(only_link(not), None, "{not}");
        }
        assert_eq!(only_link(&format!("https://a.com/{}", "x".repeat(3000))), None);
    }
}
