import type { HookAgent } from "@blossom/adapter";

export const qwenCode: HookAgent = {
  identifier: "qwen",
  tools: {
    shell: new Set(["run_shell_command"]),
    edit: new Set(["edit"]),
    write: new Set(["write_file"]),
    files: new Map([
      ["read_file", { verb: "Read", field: "file_path", withoutAName: "Reading a file" }],
      ["edit", { verb: "Edit", field: "file_path", withoutAName: "Editing a file" }],
      ["write_file", { verb: "Write", field: "file_path", withoutAName: "Writing a file" }],
      [
        "notebook_edit",
        { verb: "Edit", field: "notebook_path", withoutAName: "Editing a notebook" },
      ],
    ]),
    described: new Map([
      ["run_shell_command", "Running a command"],
      ["agent", "Running a subagent"],
    ]),
    plain: new Map([
      ["grep_search", "Searching the code"],
      ["list_directory", "Listing a folder"],
      ["exit_plan_mode", "Presenting a plan"],
    ]),
  },
  questionTools: new Set(["ask_user_question", "exit_plan_mode"]),
};
