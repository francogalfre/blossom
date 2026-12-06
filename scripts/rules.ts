import { existsSync } from "node:fs";
import { resolve } from "node:path";

export interface SourceFile {
  path: string;
  text: string;
}

export interface RuleViolation {
  path: string;
  line: number;
  rule: string;
  message: string;
}

interface LineRule {
  rule: string;
  message: string;
  appliesTo: (path: string) => boolean;
  pattern: RegExp;
}

const repositoryRoot = resolve(import.meta.dir, "..");

const sourceExtension = /\.(rs|swift|ts|tsx|js|mjs)$/;
const commandLineModes = new Set([
  "apps/macos/sources/application/removal.swift",
  "apps/macos/sources/application/selftest.swift",
]);
const conditionWait = "apps/macos/tests/eventually.swift";
const markers = ["TODO", "FIXME", "HACK", "XXX"];
const abbreviations = [
  "config",
  "cfg",
  "conf",
  "req",
  "res",
  "resp",
  "msg",
  "btn",
  "ctx",
  "idx",
  "tmp",
  "val",
  "num",
  "str",
  "cnt",
  "err",
  "e",
  "i",
  "j",
  "k",
  "arg",
  "args",
  "opt",
  "opts",
  "info",
  "desc",
  "prev",
  "curr",
  "cur",
  "src",
  "dst",
  "buf",
  "ptr",
  "ret",
  "obj",
  "elem",
  "evt",
  "ev",
  "cb",
  "cmd",
  "dir",
  "pkg",
  "repo",
  "env",
  "pos",
  "sec",
  "ms",
];
const declaredAbbreviation = new RegExp(
  `\\b(let|var|const|func|fn|static)\\s+(mut\\s+)?(${abbreviations.join("|")})\\b\\s*[:=(<]`,
);
const declaredIdentifier = /\b(let|var|const|func|fn|static)\s+(mut\s+)?id\b\s*[:=(<]/;
const appleFrameworkCrate =
  /^\s*(objc2?|block2|cocoa|core-foundation|core-graphics|security-framework)[\w-]*\s*=/m;

const logoCatalog = "apps/macos/resources/logos/catalog.json";
const adapterEntry = /^adapters\/([a-z0-9]+)\/source\/main\.ts$/;
const isGenerated = (path: string) => /(^|\/)generated\/|\.xcodeproj\//.test(path);
const isSource = (path: string) => sourceExtension.test(path) && !path.endsWith(".d.ts");
const isAppSource = (path: string) =>
  path.startsWith("apps/macos/sources/") && path.endsWith(".swift");
const isView = (path: string) =>
  path.startsWith("apps/macos/sources/presentation/") &&
  path.endsWith(".swift") &&
  !path.includes("/theme/") &&
  !path.includes("/logo/");

const lineRules: LineRule[] = [
  {
    rule: "comments",
    message: "no comments in code: rename or restructure, and put the reason in the commit body",
    appliesTo: isSource,
    pattern: /(^|\s|\{)(\/\/|\/\*)/,
  },
  {
    rule: "markers",
    message: "no TODO, FIXME, HACK or XXX: open an issue instead",
    appliesTo: isSource,
    pattern: new RegExp(`\\b(${markers.join("|")})\\b`),
  },
  {
    rule: "debugging",
    message: "no dbg!, todo! or unimplemented! in Rust",
    appliesTo: (path) => path.endsWith(".rs"),
    pattern: /\b(dbg|todo|unimplemented)!/,
  },
  {
    rule: "printing",
    message: "the app prints only in its command-line modes (--selftest, --uninstall)",
    appliesTo: (path) => isAppSource(path) && !commandLineModes.has(path),
    pattern: /(^|[^.\w])(print|debugPrint|dump|NSLog)\(/,
  },
  {
    rule: "shadows",
    message: "no shadows and no glow in the app",
    appliesTo: isAppSource,
    pattern: /\.shadow\(|NSShadow\b/,
  },
  {
    rule: "relative",
    message: "times go through the String Catalog, never the relative formatters of the system",
    appliesTo: isAppSource,
    pattern: /RelativeDateTimeFormatter|\.relative\(|style: *\.relative|presentation: *\.named/,
  },
  {
    rule: "accessibility",
    message: "Blossom never asks for Accessibility",
    appliesTo: isAppSource,
    pattern: /\bAXIsProcessTrusted|\bAXUIElement|kAXTrustedCheckOptionPrompt/,
  },
  {
    rule: "sleeping",
    message: "a window test waits for a condition (eventually) and moves the clock, never sleeps",
    appliesTo: (path) =>
      path.startsWith("apps/macos/tests/") && path.endsWith(".swift") && path !== conditionWait,
    pattern: /\b(Task\.sleep|Thread\.sleep|usleep|sleep)\(/,
  },
  {
    rule: "literals",
    message: "a view takes every visual value from presentation/theme",
    appliesTo: isView,
    pattern:
      /\.padding\( *-?[0-9]|\.padding\(\.[a-zA-Z]+, *-?[0-9]|cornerRadius: *[0-9]|\.system\(size: *[0-9]|spacing: *[1-9]|\.frame\((width|height|minWidth|maxWidth|minHeight|maxHeight): *[1-9]|Color\((red|hue|white):|\.opacity\(0?\.[0-9]|\.offset\((x|y): *-?[1-9]|\.blur\(radius: *[1-9]|\.(spring|easeInOut|easeOut|easeIn|linear)\((response|duration):|lineWidth: *[1-9]|Font\.custom\(/,
  },
  {
    rule: "abbreviations",
    message: "names are long and unabbreviated: configuration, not config",
    appliesTo: isSource,
    pattern: declaredAbbreviation,
  },
  {
    rule: "abbreviations",
    message: "identifier, not id, outside the id that Identifiable requires",
    appliesTo: (path) => isSource(path) && !path.endsWith(".swift"),
    pattern: declaredIdentifier,
  },
];

export function findRuleViolations(files: readonly SourceFile[]): RuleViolation[] {
  const textByPath = new Map(files.map((file) => [file.path, file.text]));
  return files.flatMap((file) => [
    ...findLineViolations(file),
    ...findFileViolations(file, textByPath),
  ]);
}

export function describeRuleViolation(violation: RuleViolation): string {
  return `${violation.rule}: ${violation.path}:${violation.line} ${violation.message}`;
}

function findLineViolations(file: SourceFile): RuleViolation[] {
  const rules = lineRules.filter((lineRule) => lineRule.appliesTo(file.path));
  if (rules.length === 0) {
    return [];
  }
  const language = file.path.slice(file.path.lastIndexOf(".") + 1);
  return withoutStrings(file.text, language)
    .split("\n")
    .flatMap((line, index) =>
      rules
        .filter((lineRule) => lineRule.pattern.test(line))
        .map((lineRule) => ({
          path: file.path,
          line: index + 1,
          rule: lineRule.rule,
          message: lineRule.message,
        })),
    );
}

function findFileViolations(
  file: SourceFile,
  textByPath: ReadonlyMap<string, string>,
): RuleViolation[] {
  const violation = (rule: string, message: string): RuleViolation[] => [
    { path: file.path, line: 1, rule, message },
  ];
  if (isGenerated(file.path)) {
    return violation("generated", "generated code is never committed");
  }
  const adapter = adapterEntry.exec(file.path)?.[1];
  if (adapter !== undefined) {
    const logos: Record<string, string> = JSON.parse(textByPath.get(logoCatalog) ?? "{}");
    return adapter in logos && !/logo:\s*\{\s*catalog:/.test(file.text)
      ? violation("logo", `the logo of ${adapter} is in ${logoCatalog}: its manifest names it`)
      : [];
  }
  if (!file.path.endsWith("Cargo.toml") || !/^\[package\]/m.test(file.text)) {
    return [];
  }
  const folder = file.path.slice(0, -"Cargo.toml".length);
  const root = textByPath.get(`${folder}src/lib.rs`) ?? textByPath.get(`${folder}src/main.rs`);
  if (root !== undefined && !root.includes("#![deny(unused, dead_code)]")) {
    return violation("unused", "every crate denies unused code: #![deny(unused, dead_code)]");
  }
  if (file.path === "crates/domain/Cargo.toml" && /^\[dependencies\]/m.test(file.text)) {
    return violation("domain", "the domain depends on nothing");
  }
  if (file.path.startsWith("crates/") && appleFrameworkCrate.test(file.text)) {
    return violation("apple", "nothing in the core depends on Apple frameworks");
  }
  return [];
}

function withoutStrings(text: string, language: string): string {
  const quotes = language === "rs" || language === "swift" ? ['"'] : ['"', "'", "`"];
  let result = "";
  let index = 0;
  while (index < text.length) {
    const rest = text.slice(index);
    const rawString = language === "rs" ? /^r(#*)"/.exec(rest) : null;
    const closing = rawString
      ? `"${rawString[1]}`
      : language === "swift" && rest.startsWith('"""')
        ? '"""'
        : language === "rs" && /^'(\\.|\\u\{[0-9a-fA-F]+\}|[^\\'\n])'/.test(rest)
          ? "'"
          : quotes.find((quote) => rest.startsWith(quote));
    if (closing === undefined) {
      result += text[index];
      index += 1;
      continue;
    }
    const opening = rawString ? rawString[0].length : closing.length;
    const end = endOfString(text, index + opening, closing, rawString === null);
    result += text.slice(index, end).replace(/[^\n]/g, " ");
    index = end;
  }
  return result;
}

function endOfString(text: string, start: number, closing: string, hasEscapes: boolean): number {
  const stopsAtLineEnd = closing === "'";
  let index = start;
  while (index < text.length) {
    if (hasEscapes && text[index] === "\\") {
      index += 2;
      continue;
    }
    if (stopsAtLineEnd && text[index] === "\n") {
      return index;
    }
    if (text.startsWith(closing, index)) {
      return index + closing.length;
    }
    index += 1;
  }
  return index;
}

function listCheckedPaths(): string[] {
  const result = Bun.spawnSync(
    ["git", "ls-files", "--cached", "--others", "--exclude-standard", "-z"],
    { cwd: repositoryRoot },
  );
  return result.stdout
    .toString()
    .split("\0")
    .filter(
      (path) =>
        path !== "" &&
        !path.startsWith(".claude/skills/") &&
        (isSource(path) ||
          path.endsWith("Cargo.toml") ||
          path === logoCatalog ||
          isGenerated(path)) &&
        existsSync(resolve(repositoryRoot, path)),
    );
}

if (import.meta.main) {
  const files = await Promise.all(
    listCheckedPaths().map(async (path) => ({
      path,
      text: await Bun.file(resolve(repositoryRoot, path)).text(),
    })),
  );
  const violations = findRuleViolations(files);
  for (const violation of violations) {
    console.error(describeRuleViolation(violation));
  }
  process.exit(violations.length > 0 ? 1 : 0);
}
