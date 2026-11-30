/**
 * PostToolUse hook: formats the file Claude just wrote and checks its name.
 *
 * Silent on success. Exit code 2 sends stderr back to Claude, so a badly
 * named file is renamed right away instead of surfacing later in `lint`.
 */
import { existsSync } from "node:fs";
import { extname, relative, resolve } from "node:path";
import {
  describeNamingViolation,
  findNamingViolations,
} from "../../scripts/naming.ts";

/** Shape Claude Code sends on stdin; the field names are mandated by it. */
interface HookInput {
  tool_input?: { file_path?: string };
}

const blockingExitCode = 2;
const repositoryRoot = resolve(import.meta.dir, "../..");
const biome = [
  resolve(repositoryRoot, "node_modules/.bin/biome"),
  "format",
  "--write",
  "--no-errors-on-unmatched",
];
const formatters: Record<string, string[]> = {
  ".rs": ["rustfmt", "--edition", "2024"],
  ".swift": ["xcrun", "swift-format", "format", "--in-place"],
  ".ts": biome,
  ".json": biome,
};

const input: HookInput = await Bun.stdin.json();
const filePath = input.tool_input?.file_path;
const isInsideRepository =
  filePath !== undefined &&
  !relative(repositoryRoot, filePath).startsWith("..");

if (filePath === undefined || !isInsideRepository || !existsSync(filePath)) {
  process.exit(0);
}

const formatter = formatters[extname(filePath)];
if (formatter !== undefined) {
  const result = Bun.spawnSync([...formatter, filePath], {
    cwd: repositoryRoot,
  });
  if (result.exitCode !== 0) {
    console.error(`format: ${result.stderr.toString().trim()}`);
    process.exit(blockingExitCode);
  }
}

const violations = findNamingViolations([filePath]);
if (violations.length > 0) {
  console.error(violations.map(describeNamingViolation).join("\n"));
  console.error("rename it now and update every reference to it.");
  process.exit(blockingExitCode);
}
