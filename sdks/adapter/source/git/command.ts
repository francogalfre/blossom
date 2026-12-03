import { spawn } from "node:child_process";
import { statSync } from "node:fs";
import { homedir } from "node:os";
import rules from "./rules.json" with { type: "json" };

export interface GitLimits {
  deadline: number;
  largestOutput: number;
}

export interface GitOutput {
  exitCode: number;
  output: Buffer;
}

const anyoneRuns = 0o111;
const othersWrite = 0o022;
const userOfTheSystem = 0;

export const programsOfGit: readonly string[] = rules.programs;

export function findGit(programs: readonly string[]): string | undefined {
  return programs.find(isATrustedProgram);
}

export function runGit(
  program: string,
  folder: string,
  gitArguments: readonly string[],
  limits: GitLimits,
): Promise<GitOutput | undefined> {
  const milliseconds = limits.deadline - Date.now();
  if (milliseconds <= 0) {
    return Promise.resolve(undefined);
  }
  const answer = Promise.withResolvers<GitOutput | undefined>();
  const child = spawn(program, [...rules.options, ...gitArguments], {
    cwd: folder,
    env: environment(),
    stdio: ["ignore", "pipe", "ignore"],
    detached: true,
    shell: false,
  });
  const chunks: Buffer[] = [];
  let size = 0;
  const stop = (): void => {
    if (child.pid !== undefined) {
      try {
        process.kill(-child.pid, "SIGKILL");
      } catch {
        child.kill("SIGKILL");
      }
    }
    answer.resolve(undefined);
  };
  const timer = setTimeout(stop, milliseconds);
  child.stdout.on("data", (chunk: Buffer) => {
    size += chunk.byteLength;
    if (size > limits.largestOutput) {
      stop();
      return;
    }
    chunks.push(chunk);
  });
  child.on("error", () => answer.resolve(undefined));
  child.on("close", (exitCode) => {
    answer.resolve(exitCode === null ? undefined : { exitCode, output: Buffer.concat(chunks) });
  });
  return answer.promise.finally(() => clearTimeout(timer));
}

function environment(): Record<string, string> {
  const home = homedir();
  return { ...rules.environment, HOME: home, GIT_CEILING_DIRECTORIES: home };
}

function isATrustedProgram(path: string): boolean {
  try {
    const status = statSync(path);
    return (
      status.isFile() &&
      (status.mode & anyoneRuns) !== 0 &&
      (status.mode & othersWrite) === 0 &&
      (status.uid === userOfTheSystem || status.uid === process.getuid?.())
    );
  } catch {
    return false;
  }
}
