import {
  type Approval,
  type Host,
  type NewSession,
  type PermissionRequest,
  type PlanEntry,
  type Prompt,
  SessionNames,
  type Sessions,
  SessionRefusal,
  type StopReason,
  type TurnCancellation,
  titleOfPrompt,
} from "@blossom/adapter";

const beatMilliseconds = 400;
const heldSessionId = "borealis-session";
const continuedSessionId = "aurora-session";
const steps = ["Read the request", "Do the work", "Check it"];

interface Owned {
  approval: Approval;
  turns: number;
}

export class Steering implements Sessions {
  readonly #owned = new Map<string, Owned>();
  readonly #working = new Map<string, AbortController>();
  #host: Host | undefined;
  #names: SessionNames | undefined;
  #startedCount = 0;

  attach(host: Host): void {
    this.#host = host;
    this.#names = new SessionNames(host);
  }

  working(sessionId: string): AbortSignal {
    const work = new AbortController();
    this.#working.set(sessionId, work);
    return work.signal;
  }

  newSession(request: NewSession): Promise<string> {
    const host = this.#connected();
    this.#startedCount += 1;
    const sessionId = `${request.agentId}-owned-${this.#startedCount}`;
    host.startSession({ sessionId, agentId: request.agentId });
    this.#names?.observe(sessionId, { folder: request.cwd });
    this.#owned.set(sessionId, { approval: request.approval, turns: 0 });
    return Promise.resolve(sessionId);
  }

  async prompt(prompt: Prompt, cancellation: AbortSignal): Promise<StopReason> {
    const { sessionId } = prompt;
    if (sessionId === heldSessionId) {
      throw new SessionRefusal("held", "Borealis has this session open in its terminal");
    }
    const owned = this.#owned.get(sessionId);
    if (owned === undefined && sessionId !== continuedSessionId) {
      throw new SessionRefusal("unknown", `No session ${sessionId}`);
    }
    const host = this.#connected();
    const isFirstTurn = owned !== undefined && owned.turns === 0;
    if (owned !== undefined) {
      owned.turns += 1;
    }
    const title = isFirstTurn ? titleOfPrompt(prompt.text) : undefined;
    if (title !== undefined) {
      this.#names?.observe(sessionId, { promptTitle: title });
    }
    host.updateSession(sessionId, "working");
    host.reportActivity(sessionId, prompt.text);
    for (const [index] of steps.entries()) {
      host.reportPlan(sessionId, planAt(index));
      if (await paused(beatMilliseconds, cancellation)) {
        return interrupted(host, sessionId);
      }
      if (index === 1 && isFirstTurn) {
        const outcome = await host.requestPermission(
          permission(sessionId, owned.approval),
          cancellation,
        );
        if (cancellation.aborted) {
          return interrupted(host, sessionId);
        }
        if (outcome.outcome !== "selected" || outcome.optionId !== "allow") {
          host.updateSession(sessionId, "failed", "The request was rejected");
          return "end_turn";
        }
      }
    }
    host.reportPlan(sessionId, planAt(steps.length));
    host.updateSession(sessionId, "completed");
    return "end_turn";
  }

  cancelTurn(cancellation: TurnCancellation): Promise<void> {
    const { sessionId, isPromptAborted } = cancellation;
    if (isPromptAborted) {
      return Promise.resolve();
    }
    this.#working.get(sessionId)?.abort();
    this.#working.delete(sessionId);
    this.#connected().updateSession(sessionId, "completed");
    return Promise.resolve();
  }

  closeSession(sessionId: string): Promise<void> {
    if (!this.#owned.delete(sessionId)) {
      return Promise.reject(new SessionRefusal("unknown", `No session ${sessionId}`));
    }
    this.#names?.forget(sessionId);
    this.#connected().closeSession(sessionId);
    return Promise.resolve();
  }

  stop(): Promise<void> {
    for (const sessionId of this.#owned.keys()) {
      this.#names?.forget(sessionId);
      this.#connected().closeSession(sessionId);
    }
    this.#owned.clear();
    return Promise.resolve();
  }

  #connected(): Host {
    if (this.#host === undefined) {
      throw new Error("The host has not introduced itself");
    }
    return this.#host;
  }
}

function planAt(working: number): PlanEntry[] {
  return steps.map((content, index) => ({
    content,
    status: index < working ? "completed" : index === working ? "in_progress" : "pending",
  }));
}

function permission(sessionId: string, approval: Approval): PermissionRequest {
  return {
    sessionId,
    toolCall: {
      toolCallId: `${sessionId}-step`,
      title: approval === "ask_before_edits" ? "Edit README.md" : "bun run test",
    },
    options: [
      { optionId: "allow", name: "Allow", kind: "allow_once" },
      { optionId: "reject", name: "Reject", kind: "reject_once" },
    ],
  };
}

function interrupted(host: Host, sessionId: string): StopReason {
  host.updateSession(sessionId, "completed");
  return "cancelled";
}

function paused(milliseconds: number, cancellation: AbortSignal): Promise<boolean> {
  if (cancellation.aborted) {
    return Promise.resolve(true);
  }
  return new Promise((resolve) => {
    const timer = setTimeout(() => {
      cancellation.removeEventListener("abort", abort);
      resolve(false);
    }, milliseconds);
    const abort = (): void => {
      clearTimeout(timer);
      resolve(true);
    };
    cancellation.addEventListener("abort", abort, { once: true });
  });
}
