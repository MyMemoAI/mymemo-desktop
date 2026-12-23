# MyMemo for Mac and Windows

[MyMemo](https://mymemo.ai) in a window of its own: always a click away in the menu bar or notification area, with
Quick Save from any app.

- **Stays open.** Closing the window keeps MyMemo running; it can also start with the computer.
- **Quick Save.** Press the shortcut in any app (`⌃⌥M` on a Mac, `Alt+Shift+M` on Windows; change it in Settings) to
  save a link, a note or a file.
- **Sign in with your browser**, where your accounts and passwords already are.
- **Updates** install from inside the app.

macOS 12 or later, Windows 10 or later. Downloads are on the [releases page](https://github.com/MyMemoAI/mymemo-desktop/releases).

## How it works

What you see in the windows is the MyMemo web app, `app.mymemo.ai`. This repository is the shell around it, built with
[Tauri 2](https://v2.tauri.app): the windows, the menus, the shortcut, the sign-in link and the updater. It keeps only
its own settings on the computer (`settings.json`: the shortcut, the zoom, and so on); memos and the session belong to
the web app.

| | |
| --- | --- |
| `src-tauri/src/main.rs` | start-up, menus, the shortcut, Settings' commands |
| `src-tauri/src/windows.rs` | the main window, pages in windows of their own, Quick Save |
| `src-tauri/src/links.rs` | which pages load in the app and which open in the browser |
| `src-tauri/src/bridge.rs`, `inject.js` | what the web app can ask of the shell, and the events it gets |
| `src-tauri/src/sign_in.rs` | the way back from the browser (`mymemo://sign-in`) |
| `src-tauri/src/updates.rs` | looking for and installing updates |
| `src-tauri/src/text.rs` | the shell's own words, in English and Chinese |
| `shell/` | the bundled pages: the start page a window shows until the web app answers, and Settings |

### Sign-in

Google and others refuse to sign anyone in inside an app's own window. So the web app makes a request with a PKCE
challenge and opens it in the browser; after signing in there, the browser opens
`mymemo://sign-in?code=…&requestId=…`. The shell hands both to the web app, which exchanges the one-time code together
with the PKCE verifier for a session. Only the window that asked has the verifier, so another program that sees the link
can't use its code. PKCE doesn't say who made a request: another program could start a sign-in of its own, which is why
the page in the browser asks before it makes a code.

### Permissions

Pages from `app.mymemo.ai` can call one command, `web_call`, and only the calls listed in `bridge.rs`. No other site
can call anything.

## Development

Needs Node 22, pnpm and Rust, and on Windows or Linux
[what Tauri needs](https://v2.tauri.app/start/prerequisites/).

```bash
pnpm install
pnpm dev                                        # against app.mymemo.ai
MYMEMO_APP_URL=http://localhost:3000 pnpm dev   # against a web app you run; development builds only
pnpm test && (cd src-tauri && cargo test)
pnpm build                                      # an unsigned app
```

`scripts/make_icons.py` makes the icons from `icons/mymemo-1024.png`.

## Releasing

1. Bump the version in `package.json`, `src-tauri/tauri.conf.json` and `src-tauri/Cargo.toml` (and `Cargo.lock`), and
   give it a section in `CHANGELOG.md`: the app shows it when it offers the update. `pnpm test` checks both.
2. Tag the commit on `main` `v<version>` and push the tag.

`.github/workflows/release.yml` then builds, signs, notarizes and publishes; the secrets it needs are listed at its top.
