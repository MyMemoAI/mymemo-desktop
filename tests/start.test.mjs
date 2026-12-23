import assert from "node:assert/strict";
import { test } from "node:test";
import { start } from "../shell/start.js";

const TEXT = { language: "en", retry: "Try Again", starting: "Opening…", offline: "You’re offline", offlineDetail: "It opens by itself." };
const INFO = { url: "https://app.mymemo.ai/", probe: "https://app.mymemo.ai/favicon.svg", text: TEXT };

/** The page's four elements, and what happened to them. */
function page(answers) {
  const elements = {};
  const element = (id) => (elements[id] ??= { textContent: "", addEventListener: (_, run) => (elements[id].click = run) });
  const classes = new Set();
  const visited = [];
  const asked = [];
  const timers = [];
  const heard = {};
  return {
    elements, classes, visited, asked, timers, heard,
    deps: {
      invoke: async () => INFO,
      document: { documentElement: {}, body: { classList: { add: (name) => classes.add(name) } }, getElementById: element },
      location: { replace: (url) => visited.push(url) },
      fetcher: async (url) => {
        asked.push(url);
        if (!answers.shift()) throw new TypeError("no connection");
      },
      timer: (run, ms) => timers.push({ run, ms }),
      clear: () => {},
      on: (name, run) => (heard[name] = run),
    },
  };
}

test("goes to the web app when it answers", async () => {
  const { deps, visited, asked, classes } = page([true]);
  await start(deps);
  assert.deepEqual(asked, [INFO.probe]);
  assert.deepEqual(visited, [INFO.url]);
  assert.equal(classes.size, 0);
});

test("says it is offline and keeps trying: by itself, when back online, and with the button", async () => {
  const { deps, visited, elements, classes, timers, heard } = page([false, false, false, true]);
  await start(deps);
  assert.equal(elements.status.textContent, TEXT.offline);
  assert.ok(classes.has("offline"));
  await timers.at(-1).run();
  await heard.online();
  assert.deepEqual(visited, []);
  await elements.retry.click();
  assert.deepEqual(visited, [INFO.url]);
});
