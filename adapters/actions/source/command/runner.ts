import { CommandFailure } from "./failure.ts";

export interface CommandRunner {
  run(commandArguments: string[]): Promise<string>;
}

const millisecondsBeforeGivingUp = 30_000;
const foldersOfHomebrew = "/opt/homebrew/bin:/usr/local/bin";

export function findGitHubCommand(): string | undefined {
  return Bun.which("gh") ?? Bun.which("gh", { PATH: foldersOfHomebrew }) ?? undefined;
}

export class GitHubCommand implements CommandRunner {
  readonly #program: string;

  constructor(program: string) {
    this.#program = program;
  }

  async run(commandArguments: string[]): Promise<string> {
    const deadline = AbortSignal.timeout(millisecondsBeforeGivingUp);
    const child = Bun.spawn([this.#program, ...commandArguments], {
      stdin: "ignore",
      stdout: "pipe",
      stderr: "pipe",
      env: { ...Bun.env, GH_PROMPT_DISABLED: "1", GH_NO_UPDATE_NOTIFIER: "1", NO_COLOR: "1" },
      signal: deadline,
    });
    const [output, errors, exitCode] = await Promise.all([
      new Response(child.stdout).text(),
      new Response(child.stderr).text(),
      child.exited,
    ]);
    if (deadline.aborted) {
      throw new Error(`gh did not answer within ${millisecondsBeforeGivingUp / 1000} seconds`);
    }
    if (exitCode !== 0) {
      throw new CommandFailure(exitCode, errors);
    }
    return output;
  }
}
