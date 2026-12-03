import { fileNameOf, labelOfTool, shortLine } from "@blossom/adapter";

const longestLabel = 80;
const shellTools = new Set(["bash", "Bash", "exec_shell"]);
const fileTools = new Map([
  ["read", "Read"],
  ["read_file", "Read"],
  ["edit", "Edit"],
  ["edit_file", "Edit"],
  ["write", "Write"],
  ["write_file", "Write"],
]);
const commonNamesOfCodewhaleTools = new Map([
  ["exec_shell", "bash"],
  ["read_file", "read"],
  ["edit_file", "edit"],
  ["write_file", "write"],
  ["fetch_url", "fetch"],
  ["grep_files", "grep"],
  ["file_search", "glob"],
  ["list_dir", "ls"],
  ["request_user_input", "question"],
]);

export function labelOfToolCall(
  toolName: string,
  toolInput: Record<string, unknown> | undefined,
): string {
  const label = labelOfTool(commonNamesOfCodewhaleTools.get(toolName) ?? toolName);
  if (shellTools.has(toolName)) {
    const description = textIn(toolInput, "description");
    return (description && shortLine(description, longestLabel)) || label;
  }
  const verb = fileTools.get(toolName);
  const path = verb === undefined ? undefined : textIn(toolInput, "path");
  const fileName = path === undefined ? undefined : fileNameOf(path);
  return verb === undefined || fileName === undefined ? label : `${verb} ${fileName}`;
}

function textIn(toolInput: Record<string, unknown> | undefined, field: string): string | undefined {
  const value = toolInput?.[field];
  return typeof value === "string" ? value : undefined;
}
