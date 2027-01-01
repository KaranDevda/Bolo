// Runs the Tauri CLI with the name and identifier from brand.json, so a rename stays one edit.
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { homedir } from "node:os";

const brand = JSON.parse(readFileSync(new URL("../../brand.json", import.meta.url), "utf8"));
const config = JSON.stringify({ productName: brand.displayName, identifier: brand.bundleId });
const [command, ...rest] = process.argv.slice(2);
const { status } = spawnSync("tauri", [command, "--config", config, ...rest], {
  stdio: "inherit",
  env: { ...process.env, PATH: `${homedir()}/.cargo/bin:${process.env.PATH}` },
});
process.exit(status ?? 1);
