import { readFileSync } from "node:fs";
import assert from "node:assert/strict";

const text = path => readFileSync(new URL("../" + path, import.meta.url), "utf8");
const json = path => JSON.parse(text(path));
const version = json("package.json").version;
const expected = process.argv[2] ?? "v" + version;
assert.match(version, /^\d+\.\d+\.\d+$/);
assert.equal(expected, "v" + version, "Requested tag differs from the application version");
const sources = {
  packageLock: json("package-lock.json").version,
  rootPackage: json("package-lock.json").packages[""].version,
  tauri: json("src-tauri/tauri.conf.json").version,
  cargo: text("src-tauri/Cargo.toml").match(/^\[package\][\s\S]*?^version\s*=\s*"([^"]+)"/m)?.[1],
  cargoLock: text("src-tauri/Cargo.lock").match(/^name = "lannook"\r?\nversion = "([^"]+)"/m)?.[1],
};
for (const [file, value] of Object.entries(sources)) {
  assert.equal(value, version, file + " version does not match package.json");
}
console.log("LanNook " + expected + " · package, locks, Tauri and Cargo agree");
