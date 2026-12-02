import { fileNameOf, isRecord, labelOfTool, shortLine } from "@blossom/adapter";

const longestServerName = 40;
const prefixOfServerTools = "mcp_";
const verbsOfFileTools = new Map([
  ["read_file", "Read"],
  ["fs_write", "Write"],
  ["fs_append", "Write"],
  ["str_replace", "Edit"],
  ["delete_file", "Delete"],
]);
const labelsOfKiroTools = new Map([
  ["execute_bash", "Running a command"],
  ["execute_pwsh", "Running a command"],
  ["list_directory", "Listing a folder"],
  ["file_search", "Finding files"],
  ["grep_search", "Searching the code"],
  ["code", "Searching the code"],
  ["fs_write", "Writing a file"],
  ["fs_append", "Writing a file"],
  ["str_replace", "Editing a file"],
  ["delete_file", "Deleting a file"],
  ["remote_web_search", "Searching the web"],
  ["web_fetch", "Fetching a page"],
  ["invoke_sub_agent", "Running a subagent"],
  ["introspect", "Reading the documentation"],
  ["knowledge", "Searching the knowledge base"],
]);

export function labelOfToolCall(toolName: string, toolInput: unknown): string {
  const verb = verbsOfFileTools.get(toolName);
  const path = isRecord(toolInput) ? toolInput.path : undefined;
  const fileName = typeof path === "string" ? fileNameOf(path) : undefined;
  if (verb !== undefined && fileName !== undefined) {
    return `${verb} ${fileName}`;
  }
  return labelsOfKiroTools.get(toolName) ?? labelOfServerTool(toolName) ?? labelOfTool(toolName);
}

function labelOfServerTool(toolName: string): string | undefined {
  if (!toolName.startsWith(prefixOfServerTools)) {
    return undefined;
  }
  const server = toolName.slice(prefixOfServerTools.length).split("_")[0] ?? "";
  const shown = shortLine(server, longestServerName);
  return shown === undefined ? "Using a tool" : `Using ${shown}`;
}
