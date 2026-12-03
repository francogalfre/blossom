import type { Host } from "../host.ts";
import type { SessionStatus } from "../protocol/session.ts";
import { SessionNames } from "../session/names.ts";
import { SessionPlaces } from "../session/places.ts";
import type { ExtensionEvent } from "./event.ts";
import { answerOfReview, type ReviewAnswer, reviewOptions, toolCallOfReview } from "./review.ts";
import { type ExtensionStep, planOf, stepsAfter, toolInUseOf } from "./steps.ts";
import { type ExtensionTools, labelOfExtensionTool } from "./tools.ts";

type Turn = "working" | "completed";

interface TrackedSession {
  processIdentifier: number | undefined;
  turn: Turn;
  waits: ReadonlySet<string>;
  steps: readonly ExtensionStep[];
}

const eventsThatStartATurn = new Set(["input", "agent_start"]);
const reasonOfAReload = "reload";
const waitOfAPrompt = "prompt";
const mostSessionsKept = 64;

export class ExtensionSessionTracker {
  readonly #host: Host;
  readonly #agentIdentifier: string;
  readonly #tools: ExtensionTools;
  readonly #processExists: (processIdentifier: number) => boolean;
  readonly #sessions = new Map<string, TrackedSession>();
  readonly #names: SessionNames;
  readonly #places: SessionPlaces;
  readonly #reviews = new Map<string, AbortController>();

  constructor(
    host: Host,
    agentIdentifier: string,
    tools: ExtensionTools,
    processExists: (processIdentifier: number) => boolean,
  ) {
    this.#host = host;
    this.#agentIdentifier = agentIdentifier;
    this.#tools = tools;
    this.#processExists = processExists;
    this.#names = new SessionNames(host);
    this.#places = new SessionPlaces(host);
  }

  observe(event: ExtensionEvent): void {
    if (event.name === "session_shutdown") {
      if (event.reason !== reasonOfAReload) {
        this.#close(event.sessionIdentifier);
      }
      return;
    }
    if (event.name === "session_switch") {
      this.#closeTheOthersOf(event);
      return;
    }
    const session =
      this.#sessions.get(event.sessionIdentifier) ??
      (eventsThatStartATurn.has(event.name) ? this.#startedBy(event) : undefined);
    if (session === undefined) {
      return;
    }
    if (event.name === "plan_review_resolved" && event.reviewIdentifier !== undefined) {
      this.#reviews.get(event.reviewIdentifier)?.abort();
    }
    this.#names.observe(event.sessionIdentifier, {
      folder: event.folder,
      promptTitle: event.name === "input" ? event.promptTitle : undefined,
    });
    this.#places.place(event.sessionIdentifier, event.terminal);
    const startsATurn = eventsThatStartATurn.has(event.name) && session.turn !== "working";
    const endsTheTurn =
      event.name === "agent_settled" || (event.name === "agent_end" && !event.continues);
    const label =
      event.toolName === undefined
        ? undefined
        : labelOfExtensionTool(this.#tools, event.toolName, event.path);
    this.#replace(event.sessionIdentifier, session, {
      processIdentifier: event.processIdentifier ?? session.processIdentifier,
      turn: endsTheTurn ? "completed" : startsATurn ? "working" : session.turn,
      waits: endsTheTurn ? new Set() : this.#waitsAfter(event, session.waits),
      steps: stepsAfter(event, label, session.steps, startsATurn, endsTheTurn),
    });
  }

  review(event: ExtensionEvent, abandoned: AbortSignal): Promise<ReviewAnswer | undefined> {
    const { sessionIdentifier, reviewIdentifier, plan } = event;
    if (
      !this.#sessions.has(sessionIdentifier) ||
      reviewIdentifier === undefined ||
      plan === undefined
    ) {
      return Promise.resolve(undefined);
    }
    const wait = `review ${reviewIdentifier}`;
    const withdrawal = new AbortController();
    this.#reviews.get(reviewIdentifier)?.abort();
    this.#reviews.set(reviewIdentifier, withdrawal);
    this.#changeWaits(sessionIdentifier, (waits) => new Set([...waits, wait]));
    const withdrawn = AbortSignal.any([abandoned, withdrawal.signal]);
    const answered = this.#host
      .requestPermission(
        { sessionId: sessionIdentifier, toolCall: toolCallOfReview(plan), options: reviewOptions },
        withdrawn,
      )
      .then(answerOfReview);
    return Promise.race([answered, nothingOnce(withdrawn)]).finally(() => {
      if (this.#reviews.get(reviewIdentifier) === withdrawal) {
        this.#reviews.delete(reviewIdentifier);
      }
      this.#changeWaits(sessionIdentifier, (waits) => withoutOne(waits, wait));
    });
  }

  closeSessionsWhoseProcessIsGone(): void {
    for (const [sessionIdentifier, session] of this.#sessions) {
      if (
        session.processIdentifier !== undefined &&
        !this.#processExists(session.processIdentifier)
      ) {
        this.#close(sessionIdentifier);
      }
    }
  }

  #waitsAfter(event: ExtensionEvent, waits: ReadonlySet<string>): ReadonlySet<string> {
    const call = `call ${event.callIdentifier}`;
    switch (event.name) {
      case "ui_prompt_start":
        return new Set([...waits, waitOfAPrompt]);
      case "ui_prompt_end":
        return withoutOne(waits, waitOfAPrompt);
      case "tool_approval_requested":
        return new Set([...waits, call]);
      case "tool_approval_resolved":
      case "tool_execution_end":
        return withoutOne(waits, call);
      case "tool_execution_start":
        return event.toolName !== undefined && this.#tools.asking.has(event.toolName)
          ? new Set([...waits, call])
          : waits;
      case "plan_review_resolved":
        return withoutOne(waits, `review ${event.reviewIdentifier}`);
      default:
        return waits;
    }
  }

  #changeWaits(
    sessionIdentifier: string,
    change: (waits: ReadonlySet<string>) => ReadonlySet<string>,
  ): void {
    const session = this.#sessions.get(sessionIdentifier);
    if (session !== undefined) {
      this.#replace(sessionIdentifier, session, { ...session, waits: change(session.waits) });
    }
  }

  #replace(sessionIdentifier: string, before: TrackedSession, after: TrackedSession): void {
    this.#sessions.delete(sessionIdentifier);
    this.#sessions.set(sessionIdentifier, after);
    const status = statusOf(after);
    if (status !== statusOf(before)) {
      this.#host.updateSession(sessionIdentifier, status);
    }
    if (after.steps !== before.steps) {
      this.#host.reportPlan(sessionIdentifier, planOf(after.steps));
    }
    const toolInUse = toolInUseOf(after.steps);
    const isToolInUseForgotten = status !== statusOf(before) && toolInUse !== "";
    if (status === "working" && (toolInUse !== toolInUseOf(before.steps) || isToolInUseForgotten)) {
      this.#host.reportActivity(sessionIdentifier, toolInUse);
    }
  }

  #startedBy(event: ExtensionEvent): TrackedSession {
    if (this.#sessions.size >= mostSessionsKept) {
      const leastRecentlyActive = this.#sessions.keys().next().value;
      if (leastRecentlyActive !== undefined) {
        this.#close(leastRecentlyActive);
      }
    }
    this.#host.startSession({ sessionId: event.sessionIdentifier, agentId: this.#agentIdentifier });
    const session: TrackedSession = {
      processIdentifier: undefined,
      turn: "working",
      waits: new Set(),
      steps: [],
    };
    this.#sessions.set(event.sessionIdentifier, session);
    return session;
  }

  #closeTheOthersOf(event: ExtensionEvent): void {
    for (const [sessionIdentifier, session] of this.#sessions) {
      if (
        sessionIdentifier !== event.sessionIdentifier &&
        event.processIdentifier !== undefined &&
        session.processIdentifier === event.processIdentifier
      ) {
        this.#close(sessionIdentifier);
      }
    }
  }

  #close(sessionIdentifier: string): void {
    this.#names.forget(sessionIdentifier);
    this.#places.forget(sessionIdentifier);
    if (this.#sessions.delete(sessionIdentifier)) {
      this.#host.closeSession(sessionIdentifier);
    }
  }
}

function statusOf(session: TrackedSession): SessionStatus {
  return session.waits.size > 0 ? "requires_action" : session.turn;
}

function withoutOne(waits: ReadonlySet<string>, wait: string): ReadonlySet<string> {
  if (!waits.has(wait)) {
    return waits;
  }
  const kept = new Set(waits);
  kept.delete(wait);
  return kept;
}

function nothingOnce(withdrawn: AbortSignal): Promise<undefined> {
  return new Promise((resolve) => {
    if (withdrawn.aborted) {
      resolve(undefined);
    }
    withdrawn.addEventListener("abort", () => resolve(undefined), { once: true });
  });
}
