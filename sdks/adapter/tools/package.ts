#!/usr/bin/env bun
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { extname, isAbsolute, join, normalize } from "node:path";

const formatVersion = 1;
const entrySource = "source/main.ts";
const entryPath = "main.js";
const hookFolder = "hooks";
const outputFolder = "build";
const largestFile = 4 * 1024 * 1024;
const mostHooks = 8;
const identifierPattern = /^[a-z0-9]+(-[a-z0-9]+)*$/;
const versionPattern = /^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$/;
const templatePattern = /^[a-z0-9]+\.(json|toml|yaml|ts)$/;
const printablePattern = /^[\x20-\x7e]+$/;
const longestName = 128;
const largestVersionPart = 2n ** 64n - 1n;

interface Hook {
  template: string;
  target: string;
}

interface Adapter {
  displayName?: string;
  tool?: { displayName?: string; program?: string };
  hooks?: Hook[];
}

interface Package {
  name: string;
  version?: string;
  blossom?: { adapter?: Adapter };
}

interface PackagedFile {
  path: string;
  size: number;
  sha256: string;
}

function fail(reason: string): never {
  console.error(`blossom-adapter: ${reason}`);
  process.exit(1);
}

function described(bytes: Uint8Array, path: string): PackagedFile {
  if (bytes.byteLength > largestFile) {
    fail(`${path} is past ${largestFile} bytes, the most Blossom reads`);
  }
  return { path, size: bytes.byteLength, sha256: createHash("sha256").update(bytes).digest("hex") };
}

function identifierOf(adapter: Package): string {
  const identifier = adapter.name.split("/").at(-1) ?? "";
  if (!identifierPattern.test(identifier) || identifier.length > 64) {
    fail(`${adapter.name} does not end in lowercase words joined by hyphens`);
  }
  return identifier;
}

function versionOf(adapter: Package): string {
  const version = adapter.version;
  const fits =
    version !== undefined &&
    versionPattern.test(version) &&
    version.length <= 32 &&
    version.split(".").every((part) => BigInt(part) <= largestVersionPart);
  if (!fits) {
    fail(`${adapter.name} needs a version of three whole numbers in its package.json`);
  }
  return version;
}

function plain(text: unknown, what: string): string {
  const isPlain =
    typeof text === "string" &&
    text.trim().length > 0 &&
    text.length <= longestName &&
    printablePattern.test(text);
  if (!isPlain) {
    fail(`${what} must be one line of printable text, ${longestName} characters at most`);
  }
  return text;
}

function checkedHook(hook: Hook): Hook {
  const target = normalize(plain(hook.target, "the target of a template"));
  if (!templatePattern.test(hook.template)) {
    fail(
      `the template ${hook.template} must be one lowercase word with .json, .toml, .yaml or .ts`,
    );
  }
  if (extname(hook.template) !== extname(target)) {
    fail(`the template ${hook.template} must be in the format of its target ${hook.target}`);
  }
  if (isAbsolute(target) || target.startsWith("..") || target !== hook.target) {
    fail(`the target ${hook.target} must be a path inside the home folder`);
  }
  return hook;
}

const folder = process.cwd();
const adapter = JSON.parse(readFileSync(join(folder, "package.json"), "utf8")) as Package;
const identifier = identifierOf(adapter);
const version = versionOf(adapter);
const declared = adapter.blossom?.adapter;
if (declared === undefined) {
  fail(`${adapter.name} describes no blossom.adapter in its package.json`);
}
const displayName = plain(declared.displayName, "blossom.adapter.displayName");
const tool = {
  displayName: plain(declared.tool?.displayName, "blossom.adapter.tool.displayName"),
  program: plain(declared.tool?.program, "blossom.adapter.tool.program"),
};
const hooks = (declared.hooks ?? []).map(checkedHook);
if (hooks.length > mostHooks) {
  fail(`${adapter.name} has more than ${mostHooks} templates of hooks`);
}

const built = await Bun.build({
  entrypoints: [join(folder, entrySource)],
  root: folder,
  target: "bun",
  format: "esm",
  splitting: false,
  sourcemap: "none",
  minify: false,
  throw: false,
});
const [output] = built.outputs;
if (!built.success || output === undefined || built.outputs.length !== 1) {
  for (const message of built.logs) {
    console.error(message);
  }
  fail(`${adapter.name} did not build into one file`);
}

const destination = join(folder, outputFolder);
rmSync(destination, { recursive: true, force: true });
mkdirSync(destination, { recursive: true });

const entry = new Uint8Array(await output.arrayBuffer());
writeFileSync(join(destination, entryPath), entry);
const templates = hooks.map((hook) => {
  const path = `${hookFolder}/${hook.template}`;
  const bytes = readFileSync(join(folder, hook.template));
  mkdirSync(join(destination, hookFolder), { recursive: true });
  writeFileSync(join(destination, path), bytes);
  return { ...described(bytes, path), target: hook.target };
});

const manifest = {
  formatVersion,
  identifier,
  version,
  displayName,
  tool,
  entry: described(entry, entryPath),
  hooks: templates,
};
writeFileSync(join(destination, "manifest.json"), `${JSON.stringify(manifest, null, 2)}\n`);
