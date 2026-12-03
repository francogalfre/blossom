import type { HookDecision } from "./decision.ts";

export interface HookDialect {
  isTranscriptRequired: boolean;
  readsAFailureFromTheResponse: boolean;
  answerOf(decision: HookDecision): object;
}

export const claudeCodeDialect: HookDialect = {
  isTranscriptRequired: true,
  readsAFailureFromTheResponse: false,
  answerOf: (decision) => decision,
};
