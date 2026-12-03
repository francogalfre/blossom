import type { HookAgent } from "@blossom/adapter";

export const codebuddyCode: HookAgent = {
  identifier: "codebuddy",
  tools: {
    shell: new Set(),
    edit: new Set(),
    write: new Set(),
    files: new Map([
      ["Write", { verb: "Write", field: "file_path", withoutAName: "Writing a file" }],
    ]),
    described: new Map(),
    plain: new Map(),
  },
};
