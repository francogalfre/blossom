import { withEveryCharacterVisible } from "../text/visible.ts";
import { isRecord } from "../value/record.ts";
import type { AgentTools } from "./tools.ts";

const fieldsThatNameTheSubject = ["file_path", "notebook_path", "path", "url", "query", "pattern"];
const fieldsAShellCommandLeavesOut = new Set(["command", "description"]);
const prefixOfServerTools = "mcp__";

export function titleOfToolCall(
  tools: AgentTools,
  toolName: string,
  toolInput: unknown,
  agentType: string | undefined,
): string {
  const toolCall =
    shellCommandOf(tools, toolName, toolInput) ?? withItsSubject(toolName, toolInput);
  return withEveryCharacterVisible(agentType ? `${agentType}: ${toolCall}` : toolCall);
}

function shellCommandOf(
  tools: AgentTools,
  toolName: string,
  toolInput: unknown,
): string | undefined {
  const command = tools.shell.has(toolName) ? firstTextIn(toolInput, ["command"]) : undefined;
  if (command === undefined || !isRecord(toolInput)) {
    return undefined;
  }
  const otherFields = Object.entries(toolInput).filter(
    ([field]) => !fieldsAShellCommandLeavesOut.has(field),
  );
  return otherFields.length === 0
    ? command
    : `${JSON.stringify(Object.fromEntries(otherFields))} ${command}`;
}

function withItsSubject(toolName: string, toolInput: unknown): string {
  const subject = subjectOf(toolName, toolInput) ?? compactJsonOf(toolInput);
  return subject === undefined ? toolName : `${toolName} ${subject}`;
}

function subjectOf(toolName: string, toolInput: unknown): string | undefined {
  return toolName.startsWith(prefixOfServerTools)
    ? undefined
    : firstTextIn(toolInput, fieldsThatNameTheSubject);
}

function firstTextIn(toolInput: unknown, fields: string[]): string | undefined {
  if (!isRecord(toolInput)) {
    return undefined;
  }
  return fields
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
