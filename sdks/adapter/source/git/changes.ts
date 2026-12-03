import { isAbsolute } from "node:path";
import type { ChangedFile, FileChange, SessionChanges } from "../protocol/changes.ts";
import { findGit, type GitOutput, programsOfGit, runGit } from "./command.ts";

export interface ChangesReading {
  programs: readonly string[];
  millisecondsAllowed: number;
}

interface CountedLines {
  added: number;
  removed: number;
}

interface ListedPath {
  path: string;
  change: FileChange;
}

const largestOutput = 1_048_576;
const mostListedFiles = 50;
const longestName = 255;
const millisecondsOfASecond = 1_000;
const exitOfAConfigurationWithoutTheKey = 1;
const separatorOfARecord = "\0";
const prefixOfAFilter = "filter.";
const keysOfAFilter = ["clean", "smudge", "process"];
const fieldsBeforeThePath: Record<string, number> = { "1": 8, "2": 9, u: 10, "?": 1 };
const reading: ChangesReading = { programs: programsOfGit, millisecondsAllowed: 3_000 };

export async function readChanges(
  folder: string | undefined,
  since?: number,
  { programs, millisecondsAllowed }: ChangesReading = reading,
): Promise<SessionChanges | undefined> {
  try {
    const program = folder !== undefined && isAbsolute(folder) ? findGit(programs) : undefined;
    if (folder === undefined || program === undefined) {
      return undefined;
    }
    const limits = { deadline: Date.now() + millisecondsAllowed, largestOutput };
    const run = (gitArguments: readonly string[]): Promise<GitOutput | undefined> =>
      runGit(program, folder, gitArguments, limits);
    const filters = await run(["config", "--null", "--name-only", "--get-regexp", "^filter\\."]);
    const neutralized =
      filters === undefined ||
      (filters.exitCode !== 0 && filters.exitCode !== exitOfAConfigurationWithoutTheKey)
        ? undefined
        : withoutFilters(filters.output.toString("utf8"));
    if (neutralized === undefined) {
      return undefined;
    }
    const status = await run([
      ...neutralized,
      "status",
      "--porcelain=v2",
      "-z",
      "--untracked-files=all",
      "--no-renames",
      "--ignore-submodules=all",
    ]);
    const counts = await run([
      ...neutralized,
      "diff-index",
      "--numstat",
      "-z",
      "--no-renames",
      "--no-ext-diff",
      "--no-textconv",
      "--no-relative",
      "--ignore-submodules=all",
      "HEAD",
      "--",
    ]);
    if (status?.exitCode !== 0 || counts?.exitCode !== 0) {
      return undefined;
    }
    const commits = since === undefined ? undefined : await commitsSince(run, since);
    return changesOf(
      listedPaths(status.output.toString("utf8")),
      countedLines(counts.output.toString("utf8")),
      commits,
    );
  } catch {
    return undefined;
  }
}

function withoutFilters(names: string): string[] | undefined {
  const drivers = new Set<string>();
  for (const name of names.split(separatorOfARecord)) {
    const lastDot = name.lastIndexOf(".");
    if (name.startsWith(prefixOfAFilter) && lastDot > prefixOfAFilter.length) {
      drivers.add(name.slice(prefixOfAFilter.length, lastDot));
    }
  }
  if ([...drivers].some((driver) => driver.includes("="))) {
    return undefined;
  }
  return [...drivers].flatMap((driver) => [
    ...keysOfAFilter.flatMap((key) => ["-c", `${prefixOfAFilter}${driver}.${key}=`]),
    "-c",
    `${prefixOfAFilter}${driver}.required=false`,
  ]);
}

async function commitsSince(
  run: (gitArguments: readonly string[]) => Promise<GitOutput | undefined>,
  since: number,
): Promise<number | undefined> {
  const seconds = Math.floor(since / millisecondsOfASecond);
  const counted = await run(["rev-list", "--count", `--since=${seconds}`, "HEAD", "--"]);
  const commits = counted?.exitCode === 0 ? Number(counted.output.toString("utf8").trim()) : NaN;
  return Number.isSafeInteger(commits) && commits >= 0 ? commits : undefined;
}

function listedPaths(status: string): ListedPath[] {
  const records = status.split(separatorOfARecord);
  const paths: ListedPath[] = [];
  for (let index = 0; index < records.length; index += 1) {
    const record = records[index] ?? "";
    const kind = record.slice(0, 1);
    const fields = fieldsBeforeThePath[kind];
    if (kind === "2") {
      index += 1;
    }
    if (fields === undefined) {
      continue;
    }
    const parts = record.split(" ");
    const path = parts.slice(fields).join(" ");
    const change = changeOf(kind, parts[1] ?? "");
    if (path !== "" && change !== undefined) {
      paths.push({ path, change });
    }
  }
  return paths;
}

function changeOf(kind: string, states: string): FileChange | undefined {
  if (kind === "?") {
    return "added";
  }
  const [staged, unstaged] = [states.slice(0, 1), states.slice(1, 2)];
  if (staged === "A" && unstaged === "D") {
    return undefined;
  }
  if (staged === "D" || unstaged === "D") {
    return "deleted";
  }
  return staged === "A" ? "added" : "modified";
}

function countedLines(numstat: string): Map<string, CountedLines | undefined> {
  const counted = new Map<string, CountedLines | undefined>();
  for (const record of numstat.split(separatorOfARecord)) {
    const [added, removed, ...path] = record.split("\t");
    if (added === undefined || removed === undefined || path.length === 0) {
      continue;
    }
    const lines = { added: Number(added), removed: Number(removed) };
    counted.set(
      path.join("\t"),
      Number.isSafeInteger(lines.added) && Number.isSafeInteger(lines.removed) ? lines : undefined,
    );
  }
  return counted;
}

function changesOf(
  paths: ListedPath[],
  counted: Map<string, CountedLines | undefined>,
  commits: number | undefined,
): SessionChanges {
  const files = paths.map(({ path, change }): ChangedFile => {
    const lines = counted.get(path);
    return { name: nameOf(path), change, ...lines };
  });
  const changes: SessionChanges = {
    files: files.slice(0, mostListedFiles),
    unlisted: Math.max(files.length - mostListedFiles, 0),
    added: files.reduce((sum, file) => sum + (file.added ?? 0), 0),
    removed: files.reduce((sum, file) => sum + (file.removed ?? 0), 0),
  };
  return commits === undefined ? changes : { ...changes, commits };
}

function nameOf(path: string): string {
  const name = path.slice(path.lastIndexOf("/") + 1);
  return Array.from(name).slice(0, longestName).join("");
}
