export interface PermissionRequest {
  sessionId: string;
  toolCall: ToolCall;
  options: PermissionOption[];
}

export interface ToolCall {
  toolCallId: string;
  title: string;
  kind?: ToolKind;
  content?: ToolCallContent[];
}

export type ToolKind =
  | "read"
  | "edit"
  | "delete"
  | "move"
  | "search"
  | "execute"
  | "think"
  | "fetch"
  | "switch_mode"
  | "other";

export type ToolCallContent =
  | { type: "diff"; path: string; oldText?: string | null; newText: string }
  | { type: "content"; content: { type: "text"; text: string } };

export interface PermissionOption {
  optionId: string;
  name: string;
  kind: "allow_once" | "allow_always" | "reject_once" | "reject_always";
  takesNote?: boolean;
}

export type PermissionOutcome =
  | { outcome: "selected"; optionId: string; note?: string }
  | { outcome: "cancelled" };
