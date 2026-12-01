import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";

interface Workspace {
  packages: { name: string }[];
}

interface Template {
  folder: string;
  packageName: string;
  next: (name: string) => string;
}

const repositoryRoot = resolve(import.meta.dir, "..");
const templateName = "template";
const rustTemplate: Template = {
  folder: join(repositoryRoot, "sdks", "template"),
  packageName: "@blossom/template",
  next: (name) => `bun install, bun run index, then cargo test --package blossom-${name}`,
};
const languageTemplates: Record<string, Template> = {
  assemblyscript: {
    folder: join(repositoryRoot, "sdks", "assemblyscript", "template"),
    packageName: "@blossom/template-assemblyscript",
    next: (name) =>
      `bun install, bun run build in plugins/${name}, bun run index, then bun run test there`,
  },
  javascript: {
    folder: join(repositoryRoot, "sdks", "javascript", "template"),
    packageName: "@blossom/template-javascript",
    next: (name) =>
      `bun install, bun run build in plugins/${name}, bun run index, then bun run test there`,
  },
};
const builtFolders = ["build/", "node_modules/"];
const cargoManifest = "Cargo.toml";
const excludeOpening = "\nexclude = [\n";
const membersPattern = /(\nmembers = \[\n[^\]]*\]\n)/;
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

function renamed(text: string, name: string, template: Template): string {
  return text
    .replaceAll(template.packageName, `@blossom/${templateName}`)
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

function excludedFromCargo(name: string): string {
  const manifest = join(repositoryRoot, cargoManifest);
  const text = readFileSync(manifest, "utf8");
  const excluded = `    "plugins/${name}",\n`;
  const updated = text.includes(excludeOpening)
    ? text.replace(excludeOpening, `${excludeOpening}${excluded}`)
    : text.replace(membersPattern, `$1exclude = [\n${excluded}]\n`);
  writeFileSync(manifest, updated);
  return cargoManifest;
}

function create(name: string, template: Template): string[] {
  const templateFiles = [...new Bun.Glob("**/*").scanSync(template.folder)]
    .filter((templateFile) => !builtFolders.some((folder) => templateFile.startsWith(folder)))
    .toSorted();
  const written = templateFiles.map((templateFile) => ({
    target: join(repositoryRoot, "plugins", name, renamed(templateFile, name, template)),
    content: renamed(readFileSync(join(template.folder, templateFile), "utf8"), name, template),
  }));
  for (const { target, content } of written) {
    mkdirSync(dirname(target), { recursive: true });
    writeFileSync(target, content);
  }
  return written.map(({ target }) => relative(repositoryRoot, target));
}

const [name = "", language, ...rest] = process.argv.slice(2);
const template = language === undefined ? rustTemplate : languageTemplates[language];
const refused =
  rest.length > 0 || template === undefined
    ? `it takes one name, and then ${Object.keys(languageTemplates).join(" or ")} or nothing`
    : refusal(name);
if (refused !== undefined || template === undefined) {
  console.error(`plugin: ${refused}`);
  console.error("usage: bun run plugin <name> [assemblyscript | javascript]");
  process.exit(1);
}
for (const path of create(name, template)) {
  console.log(path);
}
if (template !== rustTemplate) {
  console.log(excludedFromCargo(name));
}
console.log(`\nnext: ${template.next(name)}`);
