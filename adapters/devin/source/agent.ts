import type { HookAgent } from "@blossom/adapter";

export const devinCli: HookAgent = {
  identifier: "devin",
  tools: {
    shell: new Set(["exec"]),
    edit: new Set(),
    write: new Set(),
    files: new Map(),
    described: new Map(),
    plain: new Map([
      ["exec", "Running a command"],
      ["get_output", "Reading the output of a command"],
      ["write_to_process", "Writing to a command"],
      ["kill_shell", "Stopping a command"],
      ["notebook_read", "Reading a notebook"],
      ["notebook_edit", "Editing a notebook"],
      ["exit_plan_mode", "Presenting a plan"],
      ["run_subagent", "Running a subagent"],
      ["read_subagent", "Reading a subagent"],
      ["request_scope", "Asking for access"],
    ]),
  },
  questionTools: new Set(["ask_user_question", "exit_plan_mode"]),
};
