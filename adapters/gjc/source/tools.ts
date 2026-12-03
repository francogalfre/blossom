import type { ExtensionTools } from "@blossom/adapter";

export const gajaeCodeTools: ExtensionTools = {
  commonNames: new Map([
    ["find", "glob"],
    ["ast_grep", "grep"],
    ["ast_edit", "edit"],
    ["web_search", "websearch"],
    ["todo_write", "todowrite"],
    ["subagent", "task"],
    ["ask", "question"],
  ]),
  files: new Map([
    ["read", "Read"],
    ["edit", "Edit"],
    ["write", "Write"],
  ]),
  asking: new Set(["ask"]),
};
