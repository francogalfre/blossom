import { fileNameOf, isRecord, labelOfTool } from "@blossom/adapter";

const fileTools = new Map([
  ["read_file", "Read"],
  ["edit", "Edit"],
  ["write_file", "Write"],
]);
const commonNamesOfVibeTools = new Map([
  ["read_file", "read"],
  ["write_file", "write"],
  ["start", "bash"],
  ["process_start", "bash"],
  ["spawn", "task"],
  ["agents_spawn", "task"],
  ["send_message", "task"],
  ["agents_send_message", "task"],
  ["web_fetch", "fetch"],
  ["todo", "todowrite"],
]);

export function labelOfToolCall(toolName: string, toolInput: unknown): string {
  const shortName = toolName.slice(toolName.lastIndexOf(".") + 1);
  const label = labelOfTool(commonNamesOfVibeTools.get(shortName) ?? shortName);
  const verb = fileTools.get(shortName);
  const path = verb === undefined ? undefined : textIn(toolInput, "file_path");
  const fileName = path === undefined ? undefined : fileNameOf(path);
  return verb === undefined || fileName === undefined ? label : `${verb} ${fileName}`;
}

function textIn(toolInput: unknown, field: string): string | undefined {
  const value = isRecord(toolInput) ? toolInput[field] : undefined;
  return typeof value === "string" ? value : undefined;
}
