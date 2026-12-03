import type { ExtensionTools } from "@blossom/adapter";

export const piTools: ExtensionTools = {
  commonNames: new Map([
    ["powershell", "shell"],
    ["find", "glob"],
  ]),
  files: new Map([
    ["read", "Read"],
    ["edit", "Edit"],
    ["write", "Write"],
  ]),
  asking: new Set(),
};
