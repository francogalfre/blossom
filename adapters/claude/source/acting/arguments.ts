import type { Approval } from "@blossom/adapter";

const permissionModes: Record<Approval, string> = {
  ask_before_commands: "acceptEdits",
  ask_before_edits: "default",
};

export function argumentsOf(
  sessionIdentifier: string,
  approval: Approval,
  isResumed: boolean,
): string[] {
  return [
    "--print",
    "--verbose",
    "--input-format",
    "stream-json",
    "--output-format",
    "stream-json",
    "--permission-prompt-tool",
    "stdio",
    "--permission-mode",
    permissionModes[approval],
    "--setting-sources=user",
    isResumed ? `--resume=${sessionIdentifier}` : `--session-id=${sessionIdentifier}`,
  ];
}
