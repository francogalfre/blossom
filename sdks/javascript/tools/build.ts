#!/usr/bin/env bun
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, isAbsolute, join, normalize } from "node:path";

const MAXIMUM_SCRIPT_SIZE = 4 * 1024 * 1024;
const ENTRIES = ["source/index.ts", "source/index.js"];
const SCRIPT_EXTENSION = ".js";
const ALLOWED_CONTROLS = new Set(["\t", "\n", "\r"]);

interface Package {
  name: string;
  blossom?: { module?: string };
}

function fail(reason: string): never {
  console.error(`blossom-javascript: ${reason}`);
  process.exit(1);
}

function destination(folder: string, plugin: Package): string {
  const module = plugin.blossom?.module;
  if (module === undefined) {
    fail(`${plugin.name} names no file under blossom.module of its package.json`);
  }
  const normalized = normalize(module);
  if (
    isAbsolute(normalized) ||
    normalized.startsWith("..") ||
    !normalized.endsWith(SCRIPT_EXTENSION)
  ) {
    fail(`blossom.module of ${plugin.name} must name a .js file inside its package`);
  }
  return join(folder, normalized);
}

function checked(script: string): string {
  if (Buffer.byteLength(script, "utf8") > MAXIMUM_SCRIPT_SIZE) {
    fail(`the script is past ${MAXIMUM_SCRIPT_SIZE} bytes, the most Blossom reads`);
  }
  for (const character of script) {
    const code = character.codePointAt(0) ?? 0;
    const isControl = code < 0x20 || (code >= 0x7f && code < 0xa0);
    if (isControl && !ALLOWED_CONTROLS.has(character)) {
      fail(`the script holds the control character U+${code.toString(16).padStart(4, "0")}`);
    }
  }
  return script;
}

const folder = process.cwd();
const plugin = JSON.parse(readFileSync(join(folder, "package.json"), "utf8")) as Package;
const written = destination(folder, plugin);
const entry = ENTRIES.map((name) => join(folder, name)).find((path) => existsSync(path));
if (entry === undefined) {
  fail(`${plugin.name} has no ${ENTRIES.join(" or ")}`);
}

const built = await Bun.build({
  entrypoints: [entry],
  root: folder,
  target: "browser",
  format: "esm",
  splitting: false,
  sourcemap: "none",
  minify: false,
  throw: false,
});
if (!built.success) {
  for (const message of built.logs) {
    console.error(message);
  }
  fail(`${plugin.name} did not build`);
}
const outputs = built.outputs.filter((output) => output.kind === "entry-point");
const [output] = outputs;
if (output === undefined || built.outputs.length !== 1) {
  fail(`${plugin.name} must build into one file`);
}
mkdirSync(dirname(written), { recursive: true });
writeFileSync(written, checked(await output.text()));
