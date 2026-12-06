interface HookInput {
  tool_input?: { command?: string };
}

interface ForbiddenCommand {
  pattern: RegExp;
  reason: string;
}

const blockingExitCode = 2;
const startOfCommand = String.raw`(?:^|[;&|(]|\$\()\s*(?:sudo\s+)?`;
const hereDocument = /<<-?\s*(['"]?)(\w+)\1[^\n]*\n[\s\S]*?\n\s*\2\s*(?:\n|$)/g;
const quoted = /'[^']*'|"(?:\\.|[^"\\])*"/g;

const forbiddenCommands: ForbiddenCommand[] = [
  {
    pattern: new RegExp(`${startOfCommand}(npm|npx|pnpm|yarn)\\b`, "m"),
    reason: "this repository runs everything through bun: use bun run <script> or bunx",
  },
  {
    pattern: new RegExp(
      `${startOfCommand}git\\s+push\\b[^;&|\\n]*\\s(--force(-with-lease)?|-f)\\b`,
      "m",
    ),
    reason: "never force-push: merge instead",
  },
  {
    pattern: new RegExp(`${startOfCommand}git\\s+(rebase\\b|pull\\b[^;&|\\n]*\\s--rebase\\b)`, "m"),
    reason:
      "merge, do not rebase: git merge main, with the message chore(repo): merge main into <branch>",
  },
];

export function findForbiddenCommand(command: string): string | undefined {
  const runnable = command.replace(hereDocument, "\n").replace(quoted, "''");
  return forbiddenCommands.find((forbidden) => forbidden.pattern.test(runnable))?.reason;
}

if (import.meta.main) {
  const input: HookInput = await Bun.stdin.json();
  const reason = findForbiddenCommand(input.tool_input?.command ?? "");
  if (reason !== undefined) {
    console.error(reason);
    process.exit(blockingExitCode);
  }
}
