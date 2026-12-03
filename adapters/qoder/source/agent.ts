import type { HookAgent } from "@blossom/adapter";

export const qoderCli: HookAgent = {
  identifier: "qoder",
  tools: {
    shell: new Set(["Bash"]),
    edit: new Set(),
    write: new Set(["Write"]),
    files: new Map([
      ["Read", { verb: "Read", field: "file_path", withoutAName: "Reading a file" }],
      ["Edit", { verb: "Edit", field: "file_path", withoutAName: "Editing a file" }],
      ["Write", { verb: "Write", field: "file_path", withoutAName: "Writing a file" }],
    ]),
    described: new Map([
      ["Bash", "Running a command"],
      ["Agent", "Running a subagent"],
    ]),
    plain: new Map([["ExitPlanMode", "Presenting a plan"]]),
  },
  questionTools: new Set(["AskUserQuestion", "ExitPlanMode"]),
};
