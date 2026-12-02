import { fileNameOf, isRecord, labelOfTool, shortLine } from "@blossom/adapter";

const longestLabel = 80;
const toolsOfACommand = new Set(["bash", "shell", "powershell"]);
const toolsOfASubagent = new Set(["task"]);
const verbsOfFileTools = new Map([
  ["view", "Read"],
  ["edit", "Edit"],
  ["create", "Write"],
]);

export function labelOfToolCall(toolName: string, toolInput: unknown): string {
  const tool = toolName.toLowerCase();
  if (toolsOfACommand.has(tool) || toolsOfASubagent.has(tool)) {
    const description = textIn(toolInput, "description");
    return (description && shortLine(description, longestLabel)) || labelOfTool(toolName);
  }
  const verb = verbsOfFileTools.get(tool);
  const path = textIn(toolInput, "path");
  const fileName = path === undefined ? undefined : fileNameOf(path);
  return verb === undefined || fileName === undefined
    ? labelOfTool(toolName)
    : `${verb} ${fileName}`;
}

function textIn(toolInput: unknown, field: string): string | undefined {
  const value = isRecord(toolInput) ? toolInput[field] : undefined;
  return typeof value === "string" ? value : undefined;
}
