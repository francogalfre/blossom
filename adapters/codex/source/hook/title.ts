import { isRecord, withEveryCharacterVisible } from "@blossom/adapter";

const fieldsAShellCommandLeavesOut = new Set(["command", "description"]);
const prefixOfANetworkAccess = "network-access ";

export function titleOfToolCall(
  toolName: string,
  toolInput: unknown,
  agentType: string | undefined,
): string {
  const toolCall = shellCommandOf(toolName, toolInput) ?? withItsInput(toolName, toolInput);
  return withEveryCharacterVisible(agentType ? `${agentType}: ${toolCall}` : toolCall);
}

function shellCommandOf(toolName: string, toolInput: unknown): string | undefined {
  if (toolName !== "Bash" || !isRecord(toolInput) || typeof toolInput.command !== "string") {
    return undefined;
  }
  const otherFields = Object.entries(toolInput).filter(
    ([field]) => !fieldsAShellCommandLeavesOut.has(field),
  );
  const command =
    otherFields.length === 0
      ? toolInput.command
      : `${JSON.stringify(Object.fromEntries(otherFields))} ${toolInput.command}`;
  const description = toolInput.description;
  return typeof description === "string" && description.startsWith(prefixOfANetworkAccess)
    ? `${description}: ${command}`
    : command;
}

function withItsInput(toolName: string, toolInput: unknown): string {
  const input = patchOf(toolName, toolInput) ?? compactJsonOf(toolInput);
  return input === undefined ? toolName : `${toolName} ${input}`;
}

function patchOf(toolName: string, toolInput: unknown): string | undefined {
  if (toolName !== "apply_patch" || !isRecord(toolInput) || Object.keys(toolInput).length !== 1) {
    return undefined;
  }
  return typeof toolInput.command === "string" ? toolInput.command : undefined;
}

function compactJsonOf(toolInput: unknown): string | undefined {
  const isEmpty =
    toolInput === undefined ||
    toolInput === null ||
    (isRecord(toolInput) && Object.keys(toolInput).length === 0);
  return isEmpty ? undefined : JSON.stringify(toolInput);
}
