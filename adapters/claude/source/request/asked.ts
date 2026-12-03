import type { AskedRequest, HookEvent, Host } from "@blossom/adapter";
import {
  type AskedPlan,
  askedPlanOf,
  decisionAfterPlan,
  planOptions,
  toolCallOfPlan,
} from "../permission/plan.ts";
import {
  type AskedQuestions,
  decisionAfterAnswers,
  questionsOf,
  questionsRequestOf,
} from "../question/answer.ts";

export const toolsThatAsk = new Set(["AskUserQuestion", "ExitPlanMode"]);

export function requestAskedIn(host: Host, event: HookEvent): AskedRequest | undefined {
  const questions = questionsAskedIn(event);
  if (questions !== undefined) {
    return (requests, abandoned) =>
      requests.hold(event, abandoned, async (_, withdrawn) =>
        decisionAfterAnswers(
          await host.askQuestions?.(
            questionsRequestOf(event.sessionIdentifier, questions),
            withdrawn,
          ),
          questions,
        ),
      );
  }
  const plan = planAskedIn(event);
  if (plan !== undefined) {
    return (requests, abandoned) =>
      requests.hold(event, abandoned, (_, withdrawn) =>
        host
          .requestPermission(
            {
              sessionId: event.sessionIdentifier,
              toolCall: toolCallOfPlan(plan),
              options: planOptions,
            },
            withdrawn,
          )
          .then((outcome) => decisionAfterPlan(outcome, plan)),
      );
  }
  return undefined;
}

function questionsAskedIn(event: HookEvent): AskedQuestions | undefined {
  return event.name === "PermissionRequest" && event.toolName === "AskUserQuestion"
    ? questionsOf(event.toolInput)
    : undefined;
}

function planAskedIn(event: HookEvent): AskedPlan | undefined {
  return event.name === "PermissionRequest" && event.toolName === "ExitPlanMode"
    ? askedPlanOf(event.toolInput)
    : undefined;
}
