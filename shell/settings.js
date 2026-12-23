// The Settings window: Quick Save's shortcut, starting with the computer, and updates.

const MODIFIERS = ["Control", "Alt", "Shift", "Super"];
const NAMES = {
  mac: { Control: "⌃", Alt: "⌥", Shift: "⇧", Super: "⌘" },
  other: { Control: "Ctrl", Alt: "Alt", Shift: "Shift", Super: "Win" },
};
const KEYS = {
  Minus: "-", Equal: "=", BracketLeft: "[", BracketRight: "]", Backslash: "\\", Semicolon: ";", Quote: "'",
  Comma: ",", Period: ".", Slash: "/", Backquote: "`", ArrowUp: "↑", ArrowDown: "↓", ArrowLeft: "←", ArrowRight: "→",
};
/** The keys a shortcut can end with, by the place on the keyboard (`event.code`), so it stays put in every layout. */
const USABLE = /^(Key[A-Z]|Digit[0-9]|F([1-9]|1[0-9]|2[0-4])|Space|Enter|Home|End|PageUp|PageDown|Insert|Delete)$/;

/**
 * What a key press makes: `{ shortcut }` as the app stores it ("Control+Alt+KeyM"), `{ waiting }` while only
 * modifiers are down, or `{ missing }` when nothing but a letter, or a letter with Shift, was pressed: that would
 * take the letter away from every app.
 */
export function readShortcut(event) {
  const held = MODIFIERS.filter((name) => event[{ Control: "ctrlKey", Alt: "altKey", Shift: "shiftKey", Super: "metaKey" }[name]]);
  if (!USABLE.test(event.code) && !(event.code in KEYS)) return { waiting: true };
  if (!held.some((name) => name !== "Shift")) return { missing: true };
  return { shortcut: [...held, event.code].join("+") };
}

/** "⌃⌥M" on a Mac, "Alt+Shift+M" elsewhere. */
export function showShortcut(shortcut, mac) {
  const names = mac ? NAMES.mac : NAMES.other;
  const parts = shortcut.split("+").map((part) => names[part] ?? KEYS[part] ?? part.replace(/^(Key|Digit)/, ""));
  return parts.join(mac ? "" : "+");
}

export async function openSettings({ invoke, document, on }) {
  const at = (id) => document.getElementById(id);
  let state = await invoke("app_settings");
  const { text, mac } = state;
  document.documentElement.lang = text.language;
  document.title = text.settingsTitle;
  for (const element of document.querySelectorAll("[data-text]")) element.textContent = text[element.dataset.text];
  at("fill-hint").textContent = mac ? text.fillCopiedLinkHintMac : text.fillCopiedLinkHint;
  at("version").textContent = text.version.replace("{version}", state.version);
  at("updates-row").hidden = at("check").hidden = !state.canUpdate;

  let recording = false;
  const say = (words, problem) => {
    at("shortcut-hint").textContent = words;
    at("shortcut-hint").classList.toggle("problem", Boolean(problem));
  };
  const show = () => {
    at("record").textContent = recording ? text.shortcutRecord : state.shortcut ? showShortcut(state.shortcut, mac) : text.shortcutOff;
    at("record").classList.toggle("recording", recording);
    at("clear").hidden = !state.shortcut;
    at("reset").hidden = state.shortcut === state.defaultShortcut;
    at("fill").checked = state.fillCopiedLink;
    at("autostart").checked = state.autostart;
    at("updates").checked = state.checkUpdates;
  };
  const idle = () => (state.shortcutTaken ? say(text.shortcutTaken, true) : say(text.shortcutHint));

  const useShortcut = async (shortcut) => {
    recording = false;
    let refused = false;
    try {
      await invoke("set_shortcut", { shortcut });
    } catch (error) {
      console.warn(error);
      refused = true;
    }
    state = await invoke("app_settings");
    show();
    if (refused) say(text.shortcutTaken, true);
    else idle();
  };

  at("record").addEventListener("click", () => {
    recording = !recording;
    show();
    idle();
  });
  at("record").addEventListener("blur", () => {
    if (!recording) return;
    recording = false;
    show();
    idle();
  });
  on("keydown", (event) => {
    if (!recording) return;
    event.preventDefault();
    if (event.code === "Escape") {
      recording = false;
      show();
      idle();
      return;
    }
    const read = readShortcut(event);
    if (read.shortcut) return useShortcut(read.shortcut);
    if (read.missing) {
      const names = mac ? NAMES.mac : NAMES.other;
      const keys = MODIFIERS.filter((name) => name !== "Shift").map((name) => names[name]);
      say(text.shortcutNeedsModifier.replace("{keys}", keys.join(mac ? " " : ", ")), true);
    }
  });
  at("clear").addEventListener("click", () => useShortcut(""));
  at("reset").addEventListener("click", () => useShortcut(state.defaultShortcut));

  // A switch shows what is really set, also when changing it failed.
  const toggle = (id, command) =>
    at(id).addEventListener("change", async () => {
      try {
        await invoke(command, { enabled: at(id).checked });
      } catch (error) {
        console.warn(error);
      }
      state = await invoke("app_settings");
      show();
    });
  toggle("fill", "set_fill_copied_link");
  toggle("autostart", "set_autostart");
  toggle("updates", "set_check_updates");
  at("check").addEventListener("click", () => invoke("check_for_updates"));

  show();
  idle();
  document.querySelector("main").hidden = false;
}

if (globalThis.window?.__TAURI_INTERNALS__) {
  await openSettings({
    invoke: window.__TAURI_INTERNALS__.invoke,
    document,
    on: window.addEventListener.bind(window),
  });
}
