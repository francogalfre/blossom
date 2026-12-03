import { fileNameOf, isRecord, labelOfTool, shortLine } from "@blossom/adapter";

const longestLabel = 80;
const toolsThatSayWhatTheyDo = new Set(["Bash", "Agent"]);
const fileTools = new Map([
  ["Read", "Read"],
  ["Edit", "Edit"],
  ["Write", "Write"],
]);
const commonNamesOfKimiTools = new Map([
  ["FetchURL", "fetch"],
  ["ReadMediaFile", "read"],
  ["TodoList", "todowrite"],
]);

export function labelOfToolCall(toolName: string, toolInput: unknown): string {
  const label = labelOfTool(commonNamesOfKimiTools.get(toolName) ?? toolName);
  if (toolsThatSayWhatTheyDo.has(toolName)) {
    const description = textIn(toolInput, "description");
    return (description && shortLine(description, longestLabel)) || label;
  }
  const verb = fileTools.get(toolName);
  const path = verb === undefined ? undefined : textIn(toolInput, "path");
  const fileName = path === undefined ? undefined : fileNameOf(path);
  return verb === undefined || fileName === undefined ? label : `${verb} ${fileName}`;
}

function textIn(toolInput: unknown, field: string): string | undefined {
  const value = isRecord(toolInput) ? toolInput[field] : undefined;
  return typeof value === "string" ? value : undefined;
}
