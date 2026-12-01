import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";

const repositoryRoot = resolve(import.meta.dir, "..");
const templateFolder = join(repositoryRoot, "sdks", "template");
const pluginsFolder = join(repositoryRoot, "plugins");
const templateName = "template";
const templateFiles = [
  "Cargo.toml",
  "package.json",
  "README.md",
  "src/lib.rs",
  "tests/template.rs",
];
const namePattern = /^[a-z][a-z0-9]*$/;

function capitalized(name: string): string {
  return name.charAt(0).toUpperCase() + name.slice(1);
}

function renamed(text: string, name: string): string {
  return text
    .replaceAll(templateName, name)
    .replaceAll(capitalized(templateName), capitalized(name));
}

function create(name: string): string[] {
  const pluginFolder = join(pluginsFolder, name);
  if (!namePattern.test(name) || name === templateName) {
    throw new Error(`"${name}" must be one lowercase word of letters and digits, not "template"`);
  }
  if (existsSync(pluginFolder)) {
    throw new Error(`plugins/${name} already exists`);
  }
  return templateFiles.map((templateFile) => {
    const target = join(pluginFolder, renamed(templateFile, name));
    mkdirSync(dirname(target), { recursive: true });
    writeFileSync(target, renamed(readFileSync(join(templateFolder, templateFile), "utf8"), name));
    return target;
  });
}

if (import.meta.main) {
  const name = process.argv[2] ?? "";
  try {
    for (const written of create(name)) {
      console.log(written.slice(repositoryRoot.length + 1));
    }
    console.log(`\nnext: bun install, then cargo test --package blossom-${name}`);
  } catch (error) {
    console.error(`plugin: ${error instanceof Error ? error.message : String(error)}`);
    console.error("usage: bun run plugin <name>");
    process.exit(1);
  }
}
