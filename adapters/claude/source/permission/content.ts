import { isRecord, type ToolCall } from "@blossom/adapter";

type WhatItWouldDo = Pick<ToolCall, "kind" | "content">;

export function whatTheCallWouldDo(toolName: string, toolInput: unknown): WhatItWouldDo {
  if (!isRecord(toolInput)) {
    return {};
  }
  const { file_path: path, old_string: oldText, new_string: newText, content, command } = toolInput;
  switch (toolName) {
    case "Edit":
      return typeof path === "string" && typeof oldText === "string" && typeof newText === "string"
        ? { kind: "edit", content: [{ type: "diff", path, oldText, newText }] }
        : {};
    case "Write":
      return typeof path === "string" && typeof content === "string"
        ? { kind: "edit", content: [{ type: "diff", path, oldText: null, newText: content }] }
        : {};
    case "Bash":
      return typeof command === "string"
        ? {
            kind: "execute",
            content: [{ type: "content", content: { type: "text", text: command } }],
          }
        : {};
    default:
      return {};
  }
}
