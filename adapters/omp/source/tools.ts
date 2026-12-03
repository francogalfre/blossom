import type { ExtensionTools } from "@blossom/adapter";

export const ohMyPiTools: ExtensionTools = {
  commonNames: new Map([
    ["find", "search"],
    ["ast_grep", "grep"],
    ["ast_edit", "edit"],
    ["web_search", "websearch"],
    ["todo", "todowrite"],
    ["ask", "question"],
  ]),
  files: new Map([
    ["read", "Read"],
    ["edit", "Edit"],
    ["write", "Write"],
  ]),
  asking: new Set(["ask"]),
};
