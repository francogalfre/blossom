import { execFileSync } from "node:child_process";
import { join } from "node:path";

const repositoryRoot = join(process.cwd(), "..", "..");

export function lastChanged(...paths: string[]): Date | undefined {
  try {
    const output = execFileSync("git", ["log", "-1", "--format=%cI", "--", ...paths], {
      cwd: repositoryRoot,
      encoding: "utf8",
      stdio: ["ignore", "pipe", "ignore"],
    }).trim();
    return output.length > 0 ? new Date(output) : undefined;
  } catch {
    return undefined;
  }
}
