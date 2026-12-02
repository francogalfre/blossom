import { existsSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

interface Listed {
  identifier: string;
  title: string;
}

interface Entry {
  identifier: string;
  package: string;
  language: string;
  displayName: string;
  description: string;
  network: string[];
  sends: string[];
  tokens: string[];
  sendsWithToken: string[];
  files: string[];
  folders: string[];
  settings: string[];
  hidden: string[];
  indicator: boolean;
  commands: Listed[];
  panel: boolean;
  conformance: boolean;
  alerts?: boolean;
}

const repositoryRoot = resolve(import.meta.dir, "..");
const pluginsFolder = join(repositoryRoot, "plugins");
const indexFile = join(pluginsFolder, "index.json");
const readmeFile = join(pluginsFolder, "README.md");
const descriptionPrefix = "Blossom plugin: ";

function listed(values: string[]): string {
  return values.length === 0 ? "none" : values.map((value) => `\`${value}\``).join(", ");
}

function shows(entry: Entry): string {
  const description = entry.description.startsWith(descriptionPrefix)
    ? entry.description.slice(descriptionPrefix.length)
    : entry.description;
  return description.charAt(0).toUpperCase() + description.slice(1);
}

function tokens(entry: Entry): string {
  return entry.tokens.length === 0
    ? "none"
    : entry.tokens
        .map((token) => {
          const [host = "", form = ""] = token.split(" ");
          const posting = entry.sendsWithToken.includes(host) ? ", also when it posts" : "";
          return `\`${host}\`, as ${form}${posting}`;
        })
        .join("; ");
}

function contributes(entry: Entry): string {
  const contributions = [
    entry.indicator ? "indicator" : undefined,
    entry.panel ? "panel" : undefined,
    entry.alerts === true ? "alerts" : undefined,
    ...entry.commands.map((command) => command.title),
  ].filter((contribution) => contribution !== undefined);
  return contributions.join(", ");
}

function cell(text: string): string {
  return text.replaceAll("|", "\\|");
}

function row(entry: Entry): string {
  return [
    `[${entry.displayName}](${entry.identifier}/README.md)`,
    entry.language,
    shows(entry),
    listed(entry.network),
    listed(entry.sends),
    tokens(entry),
    listed(entry.files),
    listed(entry.folders),
    listed(entry.hidden),
    listed(entry.settings),
    contributes(entry),
    entry.conformance ? "yes" : "no",
  ]
    .map(cell)
    .join(" | ");
}

function readme(entries: Entry[]): string {
  return [
    "# Plugins",
    "",
    "The plugins of this repository, one folder each, with its README. How to write one is in [the guide](../documentation/plugins.md), and what the project accepts, what a review checks and the description of the pull request in [its section on contributing](../documentation/plugins.md#contributing-a-plugin).",
    "",
    "This page and `index.json` are written by `bun run index` from what each plugin tells the host when it is loaded, and the lint fails when they are out of date. Language is the one it is written in: Rust for a crate, AssemblyScript or JavaScript for a Bun package by the module it builds. Network is the hosts its manifest asks for and Sends those it may post to and send what it read to; Token is the host Blossom adds the token of the user to, the form of the header, and whether also when the plugin posts, which needs a grant of its own; Files are the paths it asks for and Folders the folders it asks the user to choose; Hidden are the hidden paths it declares in its `Cargo.toml` that it reads inside them; Settings are the keys of the settings the user fills in; Battery says whether its tests call the battery every plugin passes, which continuous integration runs.",
    "",
    "| Plugin | Language | What it shows | Network | Sends | Token | Files | Folders | Hidden | Settings | Contributes | Battery |",
    "|---|---|---|---|---|---|---|---|---|---|---|---|",
    ...entries.map((entry) => `| ${row(entry)} |`),
    "",
  ].join("\n");
}

function folders(): string[] {
  return readdirSync(pluginsFolder, { withFileTypes: true })
    .filter(
      (entry) => entry.isDirectory() && existsSync(join(pluginsFolder, entry.name, "README.md")),
    )
    .map((entry) => entry.name)
    .toSorted();
}

const entries = (JSON.parse(readFileSync(indexFile, "utf8")) as { plugins: Entry[] }).plugins;
const indexed = entries.map((entry) => entry.identifier).join(", ");
const found = folders().join(", ");
const written = readme(entries);

if (process.argv.includes("--check")) {
  const problems = [
    indexed === found
      ? undefined
      : `plugins/index.json lists ${indexed}, and plugins/ holds ${found}`,
    readFileSync(readmeFile, "utf8") === written
      ? undefined
      : "plugins/README.md is not what plugins/index.json says",
  ].filter((problem) => problem !== undefined);
  for (const problem of problems) {
    console.error(`index: ${problem}: run bun run index`);
  }
  process.exit(problems.length > 0 ? 1 : 0);
}
writeFileSync(readmeFile, written);
