import { isRecord, type QuestionsOutcome, type QuestionsRequest } from "@blossom/adapter";
import { allowWithInput, type HookDecision } from "../hook/decision.ts";

export interface AskedQuestions {
  input: Record<string, unknown>;
  questions: AskedQuestion[];
}

interface AskedQuestion {
  question: string;
  header: string | undefined;
  labels: string[];
}

const mostQuestions = 4;

export function questionsOf(toolInput: unknown): AskedQuestions | undefined {
  if (!isRecord(toolInput) || toolInput.answers !== undefined) {
    return undefined;
  }
  const { questions } = toolInput;
  if (!Array.isArray(questions) || questions.length === 0 || questions.length > mostQuestions) {
    return undefined;
  }
  const asked = questions.map(askedOf);
  const texts = new Set(asked.map((question) => question?.question));
  return asked.every((question) => question !== undefined) && texts.size === asked.length
    ? { input: toolInput, questions: asked }
    : undefined;
}

export function questionsRequestOf(sessionId: string, asked: AskedQuestions): QuestionsRequest {
  const headers = asked.questions.map((question) => question.header);
  return {
    sessionId,
    message: headers.every((header) => header !== undefined)
      ? headers.join(" · ")
      : `${asked.questions.length} questions`,
    questions: asked.questions.map((question) => ({
      question: question.question,
      options: question.labels.map((label, index) => ({
        optionId: optionIdOf(index),
        name: label,
      })),
      takesText: true,
    })),
  };
}

export function decisionAfterAnswers(
  outcome: QuestionsOutcome | undefined,
  asked: AskedQuestions,
): HookDecision | undefined {
  if (outcome?.outcome !== "answered" || outcome.answers.length !== asked.questions.length) {
    return undefined;
  }
  const answers = asked.questions.map((question, index) => {
    const answer = outcome.answers[index];
    if (answer === undefined) {
      return undefined;
    }
    return "text" in answer
      ? answer.text
      : question.labels.find((_, position) => optionIdOf(position) === answer.optionId);
  });
  return answers.every((answer) => answer !== undefined)
    ? allowWithInput({
        ...asked.input,
        answers: Object.fromEntries(
          asked.questions.map((question, index) => [question.question, answers[index]]),
        ),
      })
    : undefined;
}

function askedOf(question: unknown): AskedQuestion | undefined {
  if (
    !isRecord(question) ||
    typeof question.question !== "string" ||
    (question.multiSelect !== undefined && question.multiSelect !== false) ||
    !Array.isArray(question.options)
  ) {
    return undefined;
  }
  const labels = question.options.map((option: unknown) =>
    isRecord(option) && typeof option.label === "string" ? option.label : undefined,
  );
  return labels.every((label) => label !== undefined)
    ? {
        question: question.question,
        header: typeof question.header === "string" ? question.header : undefined,
        labels,
      }
    : undefined;
}

function optionIdOf(index: number): string {
  return String(index + 1);
}
