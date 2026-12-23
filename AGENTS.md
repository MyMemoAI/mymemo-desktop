# MyMemo for Mac and Windows — Agent guide

The desktop shell around the MyMemo web app. [README.md](./README.md) says how it works and where things are.

- **Keep it a shell.** Anything a member sees or does with their memos belongs in the web app (`mymemo-web`), which
  reaches every version of this app at once. This repository is for what a page can't do.
- **The bridge is a contract** between two programs released apart. `src-tauri/src/bridge.rs` lists it; the other side is
  `mymemo-web/src/desktop/bridge.ts`. Add calls, don't change them: older apps stay in use, and the web app must cope
  with "unsupported".
- **No new powers for pages.** Keep `web_call` the only command the web app can use, checked against its origin, and
  give no permission to any other site.
- **Sign-in codes and links are untrusted.** Any program can open a `mymemo://` link; `sign_in.rs` takes only the exact
  shape, and the web app checks the request id and holds the PKCE verifier.
- Words the shell shows are in `text.rs`, in every language there. Plain, short, no jargon.
- This repository is public: no secrets, member data or internal links in code, commits or issues.

## Checks

```bash
pnpm test
(cd src-tauri && cargo test)
```

CI builds both apps for every pull request and keeps them as artifacts to try. Global shortcuts, focus, the menu bar and
deep links behave differently on each system: try a change to them on a real Mac and a real Windows PC.
