// Runs before the page's own scripts in every MyMemo window (windows.rs), and does nothing on another site.
// The web app finds this app through `window.__MYMEMO_DESKTOP__` (mymemo-web `src/desktop/bridge.ts`):
//   platform    "macos" | "windows" | "linux"
//   appVersion  this app's version
//   bridge      the version of this contract
//   view        "main", "page" (a memo in a window of its own) or "quick-save"
//   call(type, payload)  a Promise; the calls are listed in src/bridge.rs
// The app speaks to the page with a "mymemo:desktop" event on window: { type, payload }.
(() => {
  const info = __INFO__;
  if (location.origin !== info.origin) return;
  const invoke = window.__TAURI_INTERNALS__.invoke;
  const call = (type, payload) => invoke("web_call", { kind: String(type), payload: payload ?? {} });
  Object.defineProperty(window, "__MYMEMO_DESKTOP__", {
    value: Object.freeze({
      platform: info.platform,
      appVersion: info.appVersion,
      bridge: info.bridge,
      view: info.view,
      call,
    }),
  });

  // A link to another site opens in the browser. The page handles its own clicks first; what it handled is left alone.
  window.addEventListener("click", (event) => {
    if (event.defaultPrevented || event.button !== 0) return;
    const link = event.target instanceof Element ? event.target.closest("a[href]") : null;
    if (!link || link.hasAttribute("download")) return;
    let url;
    try {
      url = new URL(link.href, location.href);
    } catch {
      return;
    }
    if (!["http:", "https:", "mailto:"].includes(url.protocol) || url.origin === location.origin) return;
    event.preventDefault();
    call("browser.open", { url: url.href }).catch((error) => console.warn("browser.open failed", error));
  });
})();
