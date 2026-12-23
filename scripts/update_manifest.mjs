// Writes latest.json, the update manifest the app checks (src-tauri/src/updates.rs).
//
//   node scripts/update_manifest.mjs dist 0.1.0
//
// Reads the update files the release builds left in `dist`, each with its `.sig` from Tauri's updater key.
// Platforms without a signed file are left out, and without any, no manifest is written. The notes are the
// version's section of CHANGELOG.md.
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const DOWNLOAD = "https://github.com/MyMemoAI/mymemo-desktop/releases/download";
const PLATFORMS = {
  "darwin-aarch64": (version) => `MyMemo-${version}-arm64.app.tar.gz`,
  "darwin-x86_64": (version) => `MyMemo-${version}-x86_64.app.tar.gz`,
  "windows-x86_64": (version) => `MyMemo-${version}-x64-setup.exe`,
};

/** The changelog's section for `version`, without its heading. */
export function notes(changelog, version) {
  const sections = changelog.split(/^## /m).slice(1);
  const section = sections.find((text) => text.split(/\s/, 1)[0] === version);
  return section ? section.slice(section.indexOf("\n") + 1).trim() : "";
}

export function manifest(dist, version, changelog, now = new Date()) {
  const platforms = {};
  for (const [platform, nameOf] of Object.entries(PLATFORMS)) {
    const name = nameOf(version);
    const signature = join(dist, `${name}.sig`);
    if (!existsSync(join(dist, name)) || !existsSync(signature)) continue;
    platforms[platform] = { signature: readFileSync(signature, "utf8").trim(), url: `${DOWNLOAD}/v${version}/${name}` };
  }
  if (!Object.keys(platforms).length) return null;
  return { version, notes: notes(changelog, version), pub_date: now.toISOString().replace(/\.\d+Z$/, "Z"), platforms };
}

if (import.meta.main ?? process.argv[1]?.endsWith("update_manifest.mjs")) {
  const [dist, version] = process.argv.slice(2);
  const data = manifest(dist, version, readFileSync(new URL("../CHANGELOG.md", import.meta.url), "utf8"));
  if (data) {
    writeFileSync(join(dist, "latest.json"), `${JSON.stringify(data, null, 2)}\n`);
    console.log(`latest.json for ${Object.keys(data.platforms).join(", ")}`);
  } else {
    console.log("::warning::No signed update files: no latest.json, so the apps won't be offered this version.");
  }
}
