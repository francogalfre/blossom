import { isRecord, type QuestionOption } from "@blossom/adapter";
import { allowWithInput, type HookDecision } from "../hook/decision.ts";

export interface AskedQuestion {
  question: string;
  labels: string[];
}

export function questionOf(toolInput: unknown): AskedQuestion | undefined {
  if (!isRecord(toolInput) || toolInput.answers !== undefined) {
    return undefined;
  }
  const { questions } = toolInput;
  if (!Array.isArray(questions) || questions.length !== 1) {
    return undefined;
  }
  const [asked]: unknown[] = questions;
  if (
    !isRecord(asked) ||
    typeof asked.question !== "string" ||
    (asked.multiSelect !== undefined && asked.multiSelect !== false) ||
    !Array.isArray(asked.options)
  ) {
    return undefined;
  }
  const labels = asked.options.map((option: unknown) =>
    isRecord(option) && typeof option.label === "string" ? option.label : undefined,
  );
  return labels.every((label) => label !== undefined)
    ? { question: asked.question, labels }
    : undefined;
}

export function optionsOf(question: AskedQuestion): QuestionOption[] {
  return question.labels.map((label, index) => ({ optionId: optionIdOf(index), name: label }));
}

export function decisionAfterAnswer(
  outcome: unknown,
  toolInput: unknown,
  question: AskedQuestion,
): HookDecision | undefined {
  const chosen = isRecord(outcome) && outcome.outcome === "selected" ? outcome.optionId : undefined;
  const label = question.labels.find((_, index) => optionIdOf(index) === chosen);
  if (label === undefined || !isRecord(toolInput)) {
    return undefined;
  }
  return allowWithInput({ ...toolInput, answers: { [question.question]: label } });
}

function optionIdOf(index: number): string {
  return String(index + 1);
}
