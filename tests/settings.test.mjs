import assert from "node:assert/strict";
import { test } from "node:test";
import { readShortcut, showShortcut } from "../shell/settings.js";

const press = (code, ...held) => readShortcut({ code, ctrlKey: held.includes("ctrl"), altKey: held.includes("alt"), shiftKey: held.includes("shift"), metaKey: held.includes("meta") });

test("a shortcut is the keys held and one more, always in the same order", () => {
  assert.deepEqual(press("KeyM", "alt", "ctrl"), { shortcut: "Control+Alt+KeyM" });
  assert.deepEqual(press("ArrowUp", "meta", "shift"), { shortcut: "Shift+Super+ArrowUp" });
  assert.deepEqual(press("F5", "ctrl"), { shortcut: "Control+F5" });
});

test("a letter alone, or with Shift, would be taken from every app", () => {
  assert.deepEqual(press("KeyM"), { missing: true });
  assert.deepEqual(press("KeyM", "shift"), { missing: true });
});

test("modifiers on their own, and keys no shortcut can have, are waited out", () => {
  assert.deepEqual(press("ControlLeft", "ctrl"), { waiting: true });
  assert.deepEqual(press("CapsLock", "ctrl"), { waiting: true });
  assert.deepEqual(press("NumLock", "alt"), { waiting: true });
});

test("shown the way each system writes them", () => {
  assert.equal(showShortcut("Control+Alt+KeyM", true), "⌃⌥M");
  assert.equal(showShortcut("Alt+Shift+KeyM", false), "Alt+Shift+M");
  assert.equal(showShortcut("Super+Digit1", false), "Win+1");
  assert.equal(showShortcut("Shift+Super+BracketLeft", true), "⇧⌘[");
});
