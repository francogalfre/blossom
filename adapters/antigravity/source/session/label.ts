import { fileNameOf, isRecord, labelOfTool, shortLine } from "@blossom/adapter";

const longestLabel = 80;
const longestServerName = 40;
const toolOfACommand = "run_command";
const toolOfAServer = "call_mcp_tool";
const prefixOfTheBrowser = "browser_";
const verbsOfFileTools = new Map([
  ["read_file", "Read"],
  ["write_file", "Write"],
  ["edit_file", "Edit"],
]);
const labelsOfTools = new Map([
  ["read_file", "Reading a file"],
  ["write_file", "Writing a file"],
  ["edit_file", "Editing a file"],
  ["run_command", "Running a command"],
  ["search_web", "Searching the web"],
  ["manage_task", "Managing a background task"],
  ["schedule", "Scheduling a task"],
  ["call_mcp_tool", "Using a tool"],
  ["list_resources", "Listing resources"],
  ["read_resource", "Reading a resource"],
  ["invoke_subagent", "Running a subagent"],
  ["define_subagent", "Defining a subagent"],
  ["send_message", "Messaging an agent"],
  ["manage_subagents", "Managing subagents"],
  ["ask_question", "Asking a question"],
  ["generate_image", "Generating an image"],
]);

export function labelOfToolCall(toolName: string, toolArguments: unknown): string {
  if (toolName === toolOfACommand) {
    const summary = textIn(toolArguments, "toolSummary");
    return (summary && shortLine(summary, longestLabel)) || labelOfAntigravityTool(toolName);
  }
  if (toolName === toolOfAServer) {
    const server = textIn(toolArguments, "ServerName");
    const shown = server && shortLine(server, longestServerName);
    return shown ? `Using ${shown}` : labelOfAntigravityTool(toolName);
  }
  const verb = verbsOfFileTools.get(toolName);
  const path = textIn(toolArguments, "Path");
  const fileName = path === undefined ? undefined : fileNameOf(path);
  return verb === undefined || fileName === undefined
    ? labelOfAntigravityTool(toolName)
    : `${verb} ${fileName}`;
}

function labelOfAntigravityTool(toolName: string): string {
  if (toolName.startsWith(prefixOfTheBrowser)) {
    return "Using the browser";
  }
  return labelsOfTools.get(toolName) ?? labelOfTool(toolName);
}

function textIn(toolArguments: unknown, field: string): string | undefined {
  const value = isRecord(toolArguments) ? toolArguments[field] : undefined;
  return typeof value === "string" ? value : undefined;
}
