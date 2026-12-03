import type { HookDialect } from "@blossom/adapter";

export const dialectOfDevin: HookDialect = {
  isTranscriptRequired: false,
  readsAFailureFromTheResponse: true,
  answerOf: (decision) => {
    const answer = decision.hookSpecificOutput.decision;
    return answer.behavior === "allow"
      ? { decision: "approve" }
      : { decision: "block", reason: answer.message };
  },
};
