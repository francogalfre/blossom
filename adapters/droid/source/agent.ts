import type { HookAgent } from "@blossom/adapter";

export const droid: HookAgent = {
  identifier: "droid",
  tools: {
    shell: new Set(),
    edit: new Set(),
    write: new Set(),
    files: new Map([
      ["Create", { verb: "Create", field: "file_path", withoutAName: "Creating a file" }],
      ["Edit", { verb: "Edit", field: "file_path", withoutAName: "Editing a file" }],
    ]),
    described: new Map(),
    plain: new Map([
      ["Execute", "Running a command"],
      ["FetchUrl", "Fetching a page"],
      ["ApplyPatch", "Editing files"],
    ]),
  },
};
