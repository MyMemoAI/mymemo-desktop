import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { manifest, notes } from "../scripts/update_manifest.mjs";

const read = (path) => readFileSync(new URL(`../${path}`, import.meta.url), "utf8");
const VERSION = JSON.parse(read("package.json")).version;
const CHANGELOG = "# Changelog\n\nIntro.\n\n## 1.2.0 — 2027-01-20\n\n- **New.** It works.\n\n## 1.1.0\n\n- Older.\n";

test("the version is the same everywhere, and has its notes", () => {
  assert.equal(JSON.parse(read("src-tauri/tauri.conf.json")).version, VERSION);
  assert.equal(read("src-tauri/Cargo.toml").match(/^version = "(.*)"$/m)[1], VERSION);
  assert.equal(read("src-tauri/Cargo.lock").match(/name = "mymemo-desktop"\nversion = "(.*)"/)[1], VERSION);
  assert.ok(notes(read("CHANGELOG.md"), VERSION));
});

test("signed files become the manifest and unsigned ones are left out", () => {
  const dist = mkdtempSync(join(tmpdir(), "mymemo-dist-"));
  assert.equal(manifest(dist, "1.2.0", CHANGELOG), null);
  for (const name of ["arm64.app.tar.gz", "x86_64.app.tar.gz", "x64-setup.exe"]) writeFileSync(join(dist, `MyMemo-1.2.0-${name}`), "x");
  assert.equal(manifest(dist, "1.2.0", CHANGELOG), null);
  writeFileSync(join(dist, "MyMemo-1.2.0-arm64.app.tar.gz.sig"), "c2lnLWFybQ==\n");
  writeFileSync(join(dist, "MyMemo-1.2.0-x64-setup.exe.sig"), "c2lnLXdpbg==");
  const base = "https://github.com/MyMemoAI/mymemo-desktop/releases/download/v1.2.0";
  assert.deepEqual(manifest(dist, "1.2.0", CHANGELOG, new Date("2027-01-20T09:30:00.123Z")), {
    version: "1.2.0",
    notes: "- **New.** It works.",
    pub_date: "2027-01-20T09:30:00Z",
    platforms: {
      "darwin-aarch64": { signature: "c2lnLWFybQ==", url: `${base}/MyMemo-1.2.0-arm64.app.tar.gz` },
      "windows-x86_64": { signature: "c2lnLXdpbg==", url: `${base}/MyMemo-1.2.0-x64-setup.exe` },
    },
  });
  assert.equal(notes(CHANGELOG, "1.1.0"), "- Older.");
  assert.equal(notes(CHANGELOG, "9.9.9"), "");
});
