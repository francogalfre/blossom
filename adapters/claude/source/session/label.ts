import { fileNameOf, isRecord, labelOfTool, shortLine } from "@blossom/adapter";

interface FileTool {
  verb: string;
  field: string;
  withoutAName: string;
}

const longestLabel = 80;

const fileTools = new Map<string, FileTool>([
  ["Read", { verb: "Read", field: "file_path", withoutAName: "Reading a file" }],
  ["Edit", { verb: "Edit", field: "file_path", withoutAName: "Editing a file" }],
  ["MultiEdit", { verb: "Edit", field: "file_path", withoutAName: "Editing a file" }],
  ["Write", { verb: "Write", field: "file_path", withoutAName: "Writing a file" }],
  ["NotebookEdit", { verb: "Edit", field: "notebook_path", withoutAName: "Editing a notebook" }],
]);

const describedTools = new Map([
  ["Bash", "Running a command"],
  ["Task", "Running a subagent"],
  ["Agent", "Running a subagent"],
]);

const plainTools = new Map([
  ["BashOutput", "Reading the output of a command"],
  ["KillShell", "Stopping a command"],
  ["KillBash", "Stopping a command"],
  ["Monitor", "Watching a command"],
  ["ExitPlanMode", "Presenting a plan"],
  ["SlashCommand", "Running a slash command"],
  ["ToolSearch", "Loading tools"],
  ["SendMessage", "Messaging a subagent"],
  ["TaskOutput", "Reading the output of a task"],
  ["TaskStop", "Stopping a task"],
  ["Yield", "Waiting for background work"],
]);

export function labelOfToolCall(toolName: string, toolInput: unknown): string {
  const fileTool = fileTools.get(toolName);
  if (fileTool !== undefined) {
    const fileName = textIn(toolInput, fileTool.field, fileNameOf);
    return fileName === undefined ? fileTool.withoutAName : `${fileTool.verb} ${fileName}`;
  }
  const withoutADescription = describedTools.get(toolName);
  if (withoutADescription !== undefined) {
    return (
      textIn(toolInput, "description", (text) => shortLine(text, longestLabel)) ??
      withoutADescription
    );
  }
  return plainTools.get(toolName) ?? labelOfTool(toolName);
}

function textIn(
  toolInput: unknown,
  field: string,
  shown: (text: string) => string | undefined,
): string | undefined {
  const value = isRecord(toolInput) ? toolInput[field] : undefined;
  return typeof value === "string" ? shown(value) : undefined;
}
