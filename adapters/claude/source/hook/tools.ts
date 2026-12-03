import type { AgentTools } from "@blossom/adapter";

export const toolsOfClaudeCode: AgentTools = {
  shell: new Set(["Bash"]),
  edit: new Set(["Edit"]),
  write: new Set(["Write"]),
  files: new Map([
    ["Read", { verb: "Read", field: "file_path", withoutAName: "Reading a file" }],
    ["Edit", { verb: "Edit", field: "file_path", withoutAName: "Editing a file" }],
    ["MultiEdit", { verb: "Edit", field: "file_path", withoutAName: "Editing a file" }],
    ["Write", { verb: "Write", field: "file_path", withoutAName: "Writing a file" }],
    ["NotebookEdit", { verb: "Edit", field: "notebook_path", withoutAName: "Editing a notebook" }],
  ]),
  described: new Map([
    ["Bash", "Running a command"],
    ["Task", "Running a subagent"],
    ["Agent", "Running a subagent"],
  ]),
  plain: new Map([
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
  ]),
};
