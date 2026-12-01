import type { PermissionOutcome } from "./permission.ts";

export interface QuestionRequest {
  sessionId: string;
  question: string;
  options: QuestionOption[];
}

export interface QuestionOption {
  optionId: string;
  name: string;
}

export type QuestionOutcome = PermissionOutcome;

export interface Elicitation {
  sessionId: string;
  mode: "form";
  message: string;
  requestedSchema: {
    type: "object";
    properties: Record<string, { type: "string"; oneOf: { const: string; title: string }[] }>;
    required: string[];
  };
}

export type ElicitationResult =
  | { action: "accept"; content: Record<string, string> }
  | { action: "cancel" };
