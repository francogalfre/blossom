import type { CommandRunner } from "../source/command/runner.ts";

export async function fixture(name: string): Promise<string> {
  return Bun.file(new URL(`./fixtures/${name}.json`, import.meta.url)).text();
}

export class RecordedCommand implements CommandRunner {
  readonly calls: string[][] = [];
  list = "[]";
  readonly views = new Map<string, string>();

  run(commandArguments: string[]): Promise<string> {
    this.calls.push(commandArguments);
    const [, subcommand, runIdentifier = ""] = commandArguments;
    const output = subcommand === "list" ? this.list : this.views.get(runIdentifier);
    return output === undefined
      ? Promise.reject(new Error(`no recorded output for ${commandArguments.join(" ")}`))
      : Promise.resolve(output);
  }
}
