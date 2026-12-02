import { fileNameOf, isRecord, labelOfTool, shortLine } from "@blossom/adapter";

const longestLabel = 80;
const toolsThatSayWhatTheyDo = new Set(["run_terminal_command", "spawn_subagent"]);
const fileTools = new Map([
  ["read_file", { verb: "Read", field: "target_file" }],
  ["search_replace", { verb: "Edit", field: "file_path" }],
  ["write", { verb: "Write", field: "file_path" }],
]);
const commonNamesOfGrokTools = new Map([
  ["run_terminal_command", "bash"],
  ["search_replace", "edit"],
  ["hashline_read", "read"],
  ["hashline_edit", "edit"],
  ["hashline_grep", "grep"],
  ["spawn_subagent", "task"],
]);

export function labelOfToolCall(toolName: string, toolInput: unknown): string {
  const label = labelOfTool(commonNamesOfGrokTools.get(toolName) ?? toolName);
  if (toolsThatSayWhatTheyDo.has(toolName)) {
    const description = textIn(toolInput, "description");
    return (description && shortLine(description, longestLabel)) || label;
  }
  const fileTool = fileTools.get(toolName);
  const path = fileTool === undefined ? undefined : textIn(toolInput, fileTool.field);
  const fileName = path === undefined ? undefined : fileNameOf(path);
  return fileTool === undefined || fileName === undefined ? label : `${fileTool.verb} ${fileName}`;
}

function textIn(toolInput: unknown, field: string): string | undefined {
  const value = isRecord(toolInput) ? toolInput[field] : undefined;
  return typeof value === "string" ? value : undefined;
}
