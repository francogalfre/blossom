import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";

interface Workspace {
  packages: { name: string }[];
}

const repositoryRoot = resolve(import.meta.dir, "..");
const templateFolder = join(repositoryRoot, "sdks", "template");
const templateName = "template";
const namePattern = /^[a-z][a-z0-9]*$/;
const rustKeywords = new Set([
  "abstract",
  "as",
  "async",
  "await",
  "become",
  "box",
  "break",
  "const",
  "continue",
  "crate",
  "do",
  "dyn",
  "else",
  "enum",
  "extern",
  "false",
  "final",
  "fn",
  "for",
  "gen",
  "if",
  "impl",
  "in",
  "let",
  "loop",
  "macro",
  "match",
  "mod",
  "move",
  "mut",
  "override",
  "priv",
  "pub",
  "ref",
  "return",
  "self",
  "static",
  "struct",
  "super",
  "trait",
  "true",
  "try",
  "type",
  "typeof",
  "unsafe",
  "unsized",
  "use",
  "virtual",
  "where",
  "while",
  "yield",
]);

function capitalized(name: string): string {
  return name.charAt(0).toUpperCase() + name.slice(1);
}

function renamed(text: string, name: string): string {
  return text
    .replaceAll(templateName, name)
    .replaceAll(capitalized(templateName), capitalized(name));
}

function cargoPackageNames(): Set<string> {
  const result = Bun.spawnSync(["cargo", "metadata", "--no-deps", "--format-version", "1"], {
    cwd: repositoryRoot,
  });
  if (result.exitCode !== 0) {
    throw new Error("cargo metadata failed");
  }
  const workspace = JSON.parse(result.stdout.toString()) as Workspace;
  return new Set(workspace.packages.map((cargoPackage) => cargoPackage.name));
}

function bunPackageNames(): Set<string> {
  const names = new Set<string>();
  for (const manifest of new Bun.Glob(
    "{apps,crates,sdks,adapters,plugins}/*/package.json",
  ).scanSync(repositoryRoot)) {
    const parsed = JSON.parse(readFileSync(join(repositoryRoot, manifest), "utf8")) as {
      name: string;
    };
    names.add(parsed.name);
  }
  names.add("@blossom/scripts");
  return names;
}

function refusal(name: string): string | undefined {
  if (!namePattern.test(name)) {
    return `"${name}" is not one lowercase word of letters and digits`;
  }
  if (name === templateName || rustKeywords.has(name)) {
    return `"${name}" is a word Rust or the template keeps for itself`;
  }
  if (existsSync(join(repositoryRoot, "plugins", name))) {
    return `plugins/${name} already exists`;
  }
  if (cargoPackageNames().has(`blossom-${name}`) || bunPackageNames().has(`@blossom/${name}`)) {
    return `blossom-${name} or @blossom/${name} already names a package of the workspace`;
  }
  return undefined;
}

function create(name: string): string[] {
  const templateFiles = [...new Bun.Glob("**/*").scanSync(templateFolder)].toSorted();
  const written = templateFiles.map((templateFile) => ({
    target: join(repositoryRoot, "plugins", name, renamed(templateFile, name)),
    content: renamed(readFileSync(join(templateFolder, templateFile), "utf8"), name),
  }));
  for (const { target, content } of written) {
    mkdirSync(dirname(target), { recursive: true });
    writeFileSync(target, content);
  }
  return written.map(({ target }) => relative(repositoryRoot, target));
}

const [name = "", ...rest] = process.argv.slice(2);
const refused = rest.length > 0 ? "it takes one name" : refusal(name);
if (refused !== undefined) {
  console.error(`plugin: ${refused}`);
  console.error("usage: bun run plugin <name>");
  process.exit(1);
}
for (const path of create(name)) {
  console.log(path);
}
console.log(`\nnext: bun install, bun run index, then cargo test --package blossom-${name}`);
