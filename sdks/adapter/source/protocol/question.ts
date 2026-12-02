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

export interface QuestionsRequest {
  sessionId: string;
  message: string;
  questions: AskedQuestion[];
}

export interface AskedQuestion {
  question: string;
  options: QuestionOption[];
  takesText?: boolean;
}

export type QuestionAnswer = { optionId: string } | { text: string };

export type QuestionsOutcome =
  | { outcome: "answered"; answers: QuestionAnswer[] }
  | { outcome: "cancelled" };

export interface ElicitationProperty {
  type: "string";
  title?: string;
  oneOf?: { const: string; title: string }[];
  takesText?: boolean;
}

export interface Elicitation {
  sessionId: string;
  mode: "form";
  message: string;
  requestedSchema: {
    type: "object";
    properties: Record<string, ElicitationProperty>;
    required: string[];
  };
}

export type ElicitationResult =
  | { action: "accept"; content: Record<string, string> }
  | { action: "cancel" };
