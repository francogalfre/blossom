/**
 * Fails when a file or folder name is not one single lowercase word.
 *
 * Usage: `bun scripts/naming.ts [path ...]`. Without paths it checks every
 * file git tracks or would track, so ignored (generated) output never counts.
 */
import { existsSync } from "node:fs";
import { relative, resolve } from "node:path";

export interface NamingViolation {
  /** Repository-relative path of the offending file or folder. */
  path: string;
  /** The single segment of that path that breaks the rule. */
  name: string;
}

const repositoryRoot = resolve(import.meta.dir, "..");

/** Names a tool mandates; the only exceptions to the rule. */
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
  "README.md",
  "LICENSE",
  "CLAUDE.md",
  "AGENTS.md",
  "SKILL.md",
  "skills-lock.json",
  ".gitignore",
  ".editorconfig",
]);

const mandatedFolderNames = new Set([".github", ".claude"]);

/** Folders whose contents are laid out by a third party. */
const vendoredFolders = [".claude/skills"];

const folderPattern = /^[a-z][a-z0-9]*$/;
const filePattern = /^[a-z][a-z0-9]*(\.[a-z0-9]+)?$/;

export function findNamingViolations(
  paths: readonly string[],
): NamingViolation[] {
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
        : mandatedFolderNames.has(name) || folderPattern.test(name);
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

function isOutsideTheRule(relativePath: string): boolean {
  return (
    relativePath === "" ||
    relativePath.startsWith("..") ||
    vendoredFolders.some((folder) => relativePath.startsWith(`${folder}/`)) ||
    isIgnoredByGit(relativePath)
  );
}

function isIgnoredByGit(relativePath: string): boolean {
  const result = Bun.spawnSync(
    ["git", "check-ignore", "--quiet", "--", relativePath],
    { cwd: repositoryRoot },
  );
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
