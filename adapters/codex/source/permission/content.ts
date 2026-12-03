import { isRecord, type ToolCall } from "@blossom/adapter";
import { changesOfPatch } from "./patch.ts";

type WhatItWouldDo = Pick<ToolCall, "kind" | "content">;

export function whatTheCallWouldDo(toolName: string, toolInput: unknown): WhatItWouldDo {
  if (!isRecord(toolInput) || typeof toolInput.command !== "string") {
    return {};
  }
  switch (toolName) {
    case "Bash":
      return {
        kind: "execute",
        content: [{ type: "content", content: { type: "text", text: toolInput.command } }],
      };
    case "apply_patch": {
      const changes = changesOfPatch(toolInput.command);
      return changes === undefined ? {} : { kind: "edit", content: changes };
    }
    default:
      return {};
  }
}
