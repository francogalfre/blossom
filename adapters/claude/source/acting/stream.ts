import { isRecord } from "@blossom/adapter";

export interface HookFields {
  hook_event_name: string;
  tool_name?: unknown;
  tool_use_id?: string;
  tool_input?: unknown;
  permission_suggestions?: unknown;
  agent_id?: unknown;
  prompt?: string;
}

interface ToolUse {
  name: unknown;
  input: unknown;
}

export class StreamReading {
  readonly #toolUses = new Map<string, ToolUse>();

  hookFieldsOf(message: Record<string, unknown>): HookFields[] {
    if (message.type === "result") {
      this.#toolUses.clear();
      const hasSucceeded = message.subtype === "success" && message.is_error !== true;
      return [{ hook_event_name: hasSucceeded ? "Stop" : "StopFailure" }];
    }
    if (message.parent_tool_use_id !== null || !isRecord(message.message)) {
      return [];
    }
    const { content } = message.message;
    if (!Array.isArray(content)) {
      return [];
    }
    switch (message.type) {
      case "assistant":
        return content.flatMap((block) => this.#started(block));
      case "user":
        return content.flatMap((block) => this.#ended(block));
      default:
        return [];
    }
  }

  #started(block: unknown): HookFields[] {
    if (!isRecord(block) || block.type !== "tool_use" || typeof block.id !== "string") {
      return [];
    }
    this.#toolUses.set(block.id, { name: block.name, input: block.input });
    return [
      {
        hook_event_name: "PreToolUse",
        tool_name: block.name,
        tool_use_id: block.id,
        tool_input: block.input,
      },
    ];
  }

  #ended(block: unknown): HookFields[] {
    if (!isRecord(block) || block.type !== "tool_result" || typeof block.tool_use_id !== "string") {
      return [];
    }
    const toolUse = this.#toolUses.get(block.tool_use_id);
    if (toolUse === undefined) {
      return [];
    }
    this.#toolUses.delete(block.tool_use_id);
    return [
      {
        hook_event_name: block.is_error === true ? "PostToolUseFailure" : "PostToolUse",
        tool_name: toolUse.name,
        tool_use_id: block.tool_use_id,
        tool_input: toolUse.input,
      },
    ];
  }
}

export function isTheEndOfATurn(message: Record<string, unknown>): boolean {
  return message.type === "result";
}
