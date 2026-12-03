import { terminalOfEnvironment } from "../hook/terminal.ts";
import type { SessionTerminal } from "../protocol/session.ts";
import { titleOfPrompt } from "../session/prompt.ts";
import { isRecord } from "../value/record.ts";
import { deviceOfProcess } from "./device.ts";
import type { ExtensionEvent } from "./event.ts";

const knownEvents = new Set([
  "input",
  "agent_start",
  "agent_end",
  "agent_settled",
  "tool_execution_start",
  "tool_execution_end",
  "ui_prompt_start",
  "ui_prompt_end",
  "tool_approval_requested",
  "tool_approval_resolved",
  "plan_review_requested",
  "plan_review_resolved",
  "session_switch",
  "session_shutdown",
]);
const longestIdentifier = 128;
const longestToolName = 128;
const longestPath = 4096;
const longestReason = 32;
const longestPlan = 1_048_576;
const mostProcesses = 16;

export function readExtensionEvent(
  body: unknown,
  processIdentifier: number | undefined,
  deviceOf: (processIdentifier: number) => string | undefined = deviceOfProcess,
): ExtensionEvent | undefined {
  if (!isRecord(body) || typeof body.event !== "string" || !knownEvents.has(body.event)) {
    return undefined;
  }
  const sessionIdentifier = textWithin(body.session, longestIdentifier);
  if (sessionIdentifier === undefined) {
    return undefined;
  }
  const prompt = textWithin(body.prompt, Number.POSITIVE_INFINITY);
  return {
    name: body.event,
    sessionIdentifier,
    processIdentifier,
    folder: textWithin(body.folder, longestPath),
    promptTitle: prompt === undefined ? undefined : titleOfPrompt(prompt),
    callIdentifier: textWithin(body.call, longestIdentifier),
    toolName: textWithin(body.tool, longestToolName),
    path: textWithin(body.path, longestPath),
    failed: body.failed === true,
    continues: body.continues === true,
    reason: textWithin(body.reason, longestReason),
    reviewIdentifier: textWithin(body.review, longestIdentifier),
    plan: textWithin(body.plan, longestPlan),
    terminal: terminalIn(body.terminal, processIdentifier, deviceOf),
  };
}

function terminalIn(
  terminal: unknown,
  processIdentifier: number | undefined,
  deviceOf: (processIdentifier: number) => string | undefined,
): SessionTerminal | undefined {
  if (!isRecord(terminal) || !isRecord(terminal.variables)) {
    return undefined;
  }
  const processes = Array.isArray(terminal.processes)
    ? terminal.processes
        .filter((process): process is number => Number.isSafeInteger(process))
        .slice(0, mostProcesses)
    : [];
  return terminalOfEnvironment(
    terminal.variables,
    processes,
    processIdentifier === undefined ? undefined : deviceOf(processIdentifier),
  );
}

function textWithin(value: unknown, longest: number): string | undefined {
  return typeof value === "string" && value !== "" && value.length <= longest ? value : undefined;
}
