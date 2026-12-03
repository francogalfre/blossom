import type { ToolCall } from "../protocol/permission.ts";
import { isRecord } from "../value/record.ts";
import type { AgentTools } from "./tools.ts";

type WhatItWouldDo = Pick<ToolCall, "kind" | "content">;

export function whatTheCallWouldDo(
  tools: AgentTools,
  toolName: string,
  toolInput: unknown,
): WhatItWouldDo {
  if (!isRecord(toolInput)) {
    return {};
  }
  const { file_path: path, old_string: oldText, new_string: newText, content, command } = toolInput;
  if (tools.edit.has(toolName)) {
    return typeof path === "string" && typeof oldText === "string" && typeof newText === "string"
      ? { kind: "edit", content: [{ type: "diff", path, oldText, newText }] }
      : {};
  }
  if (tools.write.has(toolName)) {
    return typeof path === "string" && typeof content === "string"
      ? { kind: "edit", content: [{ type: "diff", path, oldText: null, newText: content }] }
      : {};
  }
  if (tools.shell.has(toolName)) {
    return typeof command === "string"
      ? {
          kind: "execute",
          content: [{ type: "content", content: { type: "text", text: command } }],
        }
      : {};
  }
  return {};
}
