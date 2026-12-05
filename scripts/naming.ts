import { existsSync } from "node:fs";
import { relative, resolve } from "node:path";

export interface NamingViolation {
  path: string;
  name: string;
}

const repositoryRoot = resolve(import.meta.dir, "..");

const mandatedFileNames = new Set([
  "package.json",
  "bun.lock",
  "bunfig.toml",
  "turbo.json",
  "Cargo.toml",
  "Cargo.lock",
  "rust-toolchain.toml",
  "Package.swift",
  "project.yml",
  "lefthook.yml",
  "commitlint.config.ts",
  "next.config.ts",
  "not-found.tsx",
  "README.md",
  "LICENSE",
  "CLAUDE.md",
  "AGENTS.md",
  "SKILL.md",
  "Localizable.xcstrings",
  "skills-lock.json",
  ".gitignore",
  ".oxlintrc.json",
  ".oxfmtrc.json",
  ".editorconfig",
  "PULL_REQUEST_TEMPLATE.md",
  "SECURITY.md",
  "SUPPORT.md",
  "CODEOWNERS",
]);

const mandatedFolderNames = new Set([".github", ".claude", "ISSUE_TEMPLATE"]);

const vendoredFolders = [".claude/skills"];

const routedFolders = ["apps/landing/src/app"];

const folderPattern = /^[a-z][a-z0-9]*$/;
const privateFolderPattern = /^_[a-z][a-z0-9]*$/;
const routeGroupPattern = /^\([a-z][a-z0-9]*\)$/;
const dynamicRoutePattern = /^\[(\[)?(\.\.\.)?[a-z][a-z0-9]*(\])?\]$/;
const filePattern = /^[a-z][a-z0-9]*(\.[a-z0-9]+)?$/;

export function findNamingViolations(paths: readonly string[]): NamingViolation[] {
  const violations = new Map<string, NamingViolation>();

  for (const path of paths) {
    const relativePath = relative(repositoryRoot, resolve(path));
    if (isOutsideTheRule(relativePath)) {
      continue;
    }

    const segments = relativePath.split("/");
    segments.forEach((name, position) => {
      const isFile = position === segments.length - 1;
      const isValid = isFile
        ? mandatedFileNames.has(name) || filePattern.test(name)
        : isValidFolderName(name, segments.slice(0, position).join("/"));
      if (!isValid) {
        const violationPath = segments.slice(0, position + 1).join("/");
        violations.set(violationPath, { path: violationPath, name });
      }
    });
  }

  return [...violations.values()];
}

export function describeNamingViolation(violation: NamingViolation): string {
  return `naming: "${violation.name}" in ${violation.path} must be one lowercase word (use folders to add context)`;
}

function isValidFolderName(name: string, parentPath: string): boolean {
  return (
    mandatedFolderNames.has(name) ||
    folderPattern.test(name) ||
    ((privateFolderPattern.test(name) ||
      routeGroupPattern.test(name) ||
      dynamicRoutePattern.test(name)) &&
      isRouted(parentPath))
  );
}

function isRouted(folderPath: string): boolean {
  return routedFolders.some(
    (folder) => folderPath === folder || folderPath.startsWith(`${folder}/`),
  );
}

function isOutsideTheRule(relativePath: string): boolean {
  return (
    relativePath === "" ||
    relativePath.startsWith("..") ||
    vendoredFolders.some((folder) => relativePath.startsWith(`${folder}/`)) ||
    isIgnoredByGit(relativePath)
  );
}

function isIgnoredByGit(relativePath: string): boolean {
  const result = Bun.spawnSync(["git", "check-ignore", "--quiet", "--", relativePath], {
    cwd: repositoryRoot,
  });
  return result.exitCode === 0;
}

function listRepositoryPaths(): string[] {
  const result = Bun.spawnSync(
    ["git", "ls-files", "--cached", "--others", "--exclude-standard", "-z"],
    { cwd: repositoryRoot },
  );
  return result.stdout
    .toString()
    .split("\0")
    .filter((path) => path !== "" && existsSync(resolve(repositoryRoot, path)));
}

if (import.meta.main) {
  const requestedPaths = process.argv.slice(2);
  const paths =
    requestedPaths.length > 0
      ? requestedPaths
      : listRepositoryPaths().map((path) => resolve(repositoryRoot, path));
  const violations = findNamingViolations(paths);

  for (const violation of violations) {
    console.error(describeNamingViolation(violation));
  }
  process.exit(violations.length > 0 ? 1 : 0);
}
