import { fileNameOf, isRecord, labelOfTool } from "@blossom/adapter";

const fileTools = new Map([
  ["read_file", "Read"],
  ["patch", "Edit"],
  ["write_file", "Write"],
]);
const commonNamesOfHermesTools = new Map([
  ["terminal", "bash"],
  ["read_file", "read"],
  ["patch", "edit"],
  ["write_file", "write"],
  ["search_files", "grep"],
  ["delegate_task", "task"],
  ["clarify", "question"],
  ["web_extract", "fetch"],
  ["todo_list", "todowrite"],
]);

export function labelOfToolCall(toolName: string, toolInput: unknown): string {
  const label = labelOfTool(commonNamesOfHermesTools.get(toolName) ?? toolName);
  const verb = fileTools.get(toolName);
  const path = verb === undefined ? undefined : textIn(toolInput, "path");
  const fileName = path === undefined ? undefined : fileNameOf(path);
  return verb === undefined || fileName === undefined ? label : `${verb} ${fileName}`;
}

function textIn(toolInput: unknown, field: string): string | undefined {
  const value = isRecord(toolInput) ? toolInput[field] : undefined;
  return typeof value === "string" ? value : undefined;
}
