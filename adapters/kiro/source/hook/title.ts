import { isRecord, withEveryCharacterVisible } from "@blossom/adapter";

const toolsOfACommand = new Set(["execute_bash", "execute_pwsh"]);
const fieldsThatNameTheSubject = ["path", "url", "query", "pattern"];
const prefixOfServerTools = "mcp_";

export function titleOfToolCall(toolName: string, toolInput: unknown): string {
  return withEveryCharacterVisible(
    commandOf(toolName, toolInput) ?? withItsSubject(toolName, toolInput),
  );
}

function commandOf(toolName: string, toolInput: unknown): string | undefined {
  if (!toolsOfACommand.has(toolName) || !isRecord(toolInput)) {
    return undefined;
  }
  const { command, ...otherFields } = toolInput;
  if (typeof command !== "string" || command === "") {
    return undefined;
  }
  return Object.keys(otherFields).length === 0
    ? command
    : `${JSON.stringify(otherFields)} ${command}`;
}

function withItsSubject(toolName: string, toolInput: unknown): string {
  const subject = subjectOf(toolName, toolInput) ?? compactJsonOf(toolInput);
  return subject === undefined ? toolName : `${toolName} ${subject}`;
}

function subjectOf(toolName: string, toolInput: unknown): string | undefined {
  if (toolName.startsWith(prefixOfServerTools) || !isRecord(toolInput)) {
    return undefined;
  }
  return fieldsThatNameTheSubject
    .map((field) => toolInput[field])
    .find((value): value is string => typeof value === "string" && value !== "");
}

function compactJsonOf(toolInput: unknown): string | undefined {
  const isEmpty =
    toolInput === undefined ||
    toolInput === null ||
    (isRecord(toolInput) && Object.keys(toolInput).length === 0);
  return isEmpty ? undefined : JSON.stringify(toolInput);
}
