import type { ExtensionTools } from "@blossom/adapter";

export const mimoCodeTools: ExtensionTools = {
  commonNames: new Map(),
  files: new Map([
    ["read", "Read"],
    ["edit", "Edit"],
    ["multiedit", "Edit"],
    ["write", "Write"],
  ]),
  asking: new Set(),
};
