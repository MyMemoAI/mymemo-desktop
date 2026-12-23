// Goes to the web app once it can be reached, and says so while it can't.
// A web view that starts offline would otherwise stay blank: after a restart the computer is often not online yet.

const TIMEOUT = 15_000;
const AGAIN = 5_000;

/** Whether the web app answers. Any answer will do; `no-cors` hides which, and only a failure to connect throws. */
export async function reachable(probe, fetcher = fetch) {
  try {
    await fetcher(probe, { mode: "no-cors", cache: "no-store", signal: AbortSignal.timeout(TIMEOUT) });
    return true;
  } catch {
    return false;
  }
}

export async function start({ invoke, document, location, fetcher, timer = setTimeout, clear = clearTimeout, on = () => {} }) {
  const { url, probe, text } = await invoke("start_info");
  const show = (id, value) => (document.getElementById(id).textContent = value);
  document.documentElement.lang = text.language;
  show("retry", text.retry);
  show("status", text.starting);

  let trying = false;
  let next;
  const attempt = async () => {
    if (trying) return;
    trying = true;
    clear(next);
    if (await reachable(probe, fetcher)) return location.replace(url);
    trying = false;
    document.body.classList.add("offline");
    show("status", text.offline);
    show("detail", text.offlineDetail);
    next = timer(attempt, AGAIN);
  };
  document.getElementById("retry").addEventListener("click", attempt);
  on("online", attempt);
  await attempt();
}

if (globalThis.window?.__TAURI_INTERNALS__) {
  await start({
    invoke: window.__TAURI_INTERNALS__.invoke,
    document,
    location,
    fetcher: fetch.bind(window),
    on: window.addEventListener.bind(window),
  });
}
