//! Coming back from the browser after signing in.
//!
//! Google and others refuse to sign anyone in inside an app's own web view, so the web app opens its
//! `/desktop-login` page in the member's browser and that page ends at
//! `mymemo://sign-in?code=<one-time code>&requestId=<the request>` (`&new=1` for an account just made). The code is worth nothing on its own: only
//! the web app in this window holds the PKCE verifier that turns it into a session (mymemo-web
//! `src/desktop/signIn.ts`, mymemo-service `/auth/extension-handoff`). This app only carries it across.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::Url;

pub const SCHEME: &str = "mymemo";
/// The service keeps a code for two minutes.
const LIFETIME: Duration = Duration::from_secs(120);

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SignIn {
    pub code: String,
    pub request_id: String,
    /// The web app greets a new member with its first-run guide.
    pub new_account: bool,
}

fn plain(text: &str, extra: &str, len: std::ops::RangeInclusive<usize>) -> bool {
    len.contains(&text.len()) && text.chars().all(|c| c.is_ascii_alphanumeric() || extra.contains(c))
}

/// The sign-in a `mymemo://` link carries. Any page or app can open such a link, so anything that isn't
/// exactly the shape the service hands out is dropped here.
pub fn parse(url: &Url) -> Option<SignIn> {
    if url.scheme() != SCHEME || url.host_str() != Some("sign-in") {
        return None;
    }
    let get = |name: &str| url.query_pairs().find(|(key, _)| key == name).map(|(_, value)| value.into_owned());
    let (code, request_id) = (get("code")?, get("requestId")?);
    let good = code.starts_with("ext_") && plain(&code, "_-", 32..=160) && plain(&request_id, "._:-", 12..=160);
    good.then(|| SignIn { code, request_id, new_account: get("new").as_deref() == Some("1") })
}

/// The sign-in waiting for the web app to take it: the page may still be loading when the link arrives.
#[derive(Default)]
pub struct Pending(Mutex<Option<(SignIn, Instant)>>);

impl Pending {
    pub fn put(&self, sign_in: SignIn) {
        *self.0.lock().unwrap() = Some((sign_in, Instant::now()));
    }

    /// Hands it over once.
    pub fn take(&self) -> Option<SignIn> {
        let (sign_in, at) = self.0.lock().unwrap().take()?;
        (at.elapsed() < LIFETIME).then_some(sign_in)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CODE: &str = "ext_abcdefghijklmnopqrstuvwxyz0123456789-_ABCDE";

    fn at(url: &str) -> Option<SignIn> {
        parse(&Url::parse(url).unwrap())
    }

    #[test]
    fn a_sign_in_link_is_read() {
        let found = at(&format!("mymemo://sign-in?code={CODE}&requestId=desktop-0123456789")).unwrap();
        assert_eq!((found.code.as_str(), found.request_id.as_str(), found.new_account), (CODE, "desktop-0123456789", false));
        let new = at(&format!("mymemo://sign-in?code={CODE}&requestId=desktop-0123456789&new=1")).unwrap();
        assert!(new.new_account);
        let trailing = at(&format!("mymemo://sign-in/?requestId=desktop-0123456789&code={CODE}"));
        assert_eq!(trailing, Some(found), "browsers may add a slash");
    }

    #[test]
    fn other_links_are_not() {
        for bad in [
            format!("https://sign-in/?code={CODE}&requestId=desktop-0123456789"),
            format!("mymemo://open?code={CODE}&requestId=desktop-0123456789"),
            format!("mymemo://sign-in?code={CODE}"),
            "mymemo://sign-in?code=ext_short&requestId=desktop-0123456789".into(),
            format!("mymemo://sign-in?code={}&requestId=desktop-0123456789", CODE.replace("ext_", "abc_")),
            format!("mymemo://sign-in?code={CODE}%22%29&requestId=desktop-0123456789"),
            format!("mymemo://sign-in?code={CODE}&requestId=%3Cscript%3Ealert(1)"),
            "mymemo:sign-in".into(),
        ] {
            assert_eq!(at(&bad), None, "{bad}");
        }
    }

    #[test]
    fn it_is_handed_over_once() {
        let pending = Pending::default();
        assert_eq!(pending.take(), None);
        let sign_in = SignIn { code: CODE.into(), request_id: "desktop-0123456789".into(), new_account: true };
        pending.put(sign_in.clone());
        assert_eq!(pending.take(), Some(sign_in));
        assert_eq!(pending.take(), None);
    }
}
