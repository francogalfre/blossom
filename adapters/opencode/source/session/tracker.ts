import { type Host, SessionNames, type SessionStatus } from "@blossom/adapter";
import { PendingRequests } from "../request/pending.ts";
import type { ServiceEvent } from "../service/event.ts";
import type { SessionLineage } from "./lineage.ts";
import type { OpencodeService } from "./service.ts";
import {
  planOf,
  type ToolStep,
  toolInUseOf,
  withEveryStepEnded,
  withStepEnded,
  withStepStarted,
} from "./steps.ts";

interface TrackedSession {
  status: SessionStatus;
  steps: readonly ToolStep[];
  runningSubagents: ReadonlySet<string>;
  waitsLeftToOpencode: ReadonlySet<string>;
}

const mostSessionsKept = 64;
const mostRequestsPending = 16;
const deepestLineage = 8;
const mostLineagesKept = 4096;
const longestDirectory = 4096;

export class SessionTracker {
  readonly #host: Host;
  readonly #agentIdentifier: string;
  readonly #service: OpencodeService;
  readonly #requests: PendingRequests;
  readonly #names: SessionNames;
  readonly #sessions = new Map<string, TrackedSession>();
  readonly #lineages = new Map<string, SessionLineage>();

  constructor(host: Host, agentIdentifier: string, service: OpencodeService) {
    this.#host = host;
    this.#agentIdentifier = agentIdentifier;
    this.#service = service;
    this.#requests = new PendingRequests(host, service);
    this.#names = new SessionNames(host);
  }

  async observe(event: ServiceEvent): Promise<void> {
    switch (event.kind) {
      case "created":
        this.#remember(event.sessionIdentifier, {
          parentIdentifier: event.parentIdentifier,
          directory: event.directory,
        });
        return;
      case "deleted":
        this.#forget(event.sessionIdentifier);
        return;
      case "permissionReplied":
        this.#requests.settlePermission(event.requestIdentifier);
        this.#answeredInOpencode(`permission ${event.requestIdentifier}`);
        return;
      case "formClosed":
        this.#requests.settleForm(event.formIdentifier);
        this.#answeredInOpencode(`form ${event.formIdentifier}`);
        return;
      default:
        break;
    }
    const rootIdentifier = await this.#rootOf(event.sessionIdentifier);
    if (rootIdentifier === undefined) {
      return;
    }
    if (rootIdentifier === event.sessionIdentifier) {
      this.#observeOwn(event, rootIdentifier);
    } else {
      this.#observeSubagent(event, rootIdentifier);
    }
  }

  adopt(sessionIdentifier: string, directory: string): void {
    this.#remember(sessionIdentifier, { parentIdentifier: undefined, directory });
    this.#change(sessionIdentifier, (session) => session, true);
  }

  isTracking(sessionIdentifier: string): boolean {
    return this.#sessions.has(sessionIdentifier);
  }

  release(sessionIdentifier: string): void {
    this.#close(sessionIdentifier);
  }

  forgetEverything(): void {
    for (const sessionIdentifier of Array.from(this.#sessions.keys())) {
      this.#close(sessionIdentifier);
    }
    this.#lineages.clear();
  }

  #observeOwn(event: ServiceEvent, sessionIdentifier: string): void {
    switch (event.kind) {
      case "started":
        this.#change(sessionIdentifier, (session) => working(session), true);
        return;
      case "succeeded":
        this.#change(sessionIdentifier, (session) => finished(session, "completed"));
        return;
      case "failed":
        this.#change(sessionIdentifier, (session) => finished(session, "failed"));
        return;
      case "interrupted":
        this.#change(sessionIdentifier, (session) => finished(session, "completed"));
        return;
      case "toolStarted":
        this.#change(sessionIdentifier, (session) => ({
          ...session,
          steps: withStepStarted(session.steps, event.toolIdentifier, event.toolName),
        }));
        return;
      case "toolEnded":
        this.#change(sessionIdentifier, (session) => ({
          ...session,
          steps: withStepEnded(session.steps, event.toolIdentifier, event.hasSucceeded),
        }));
        return;
      default:
        this.#observeRequest(event, sessionIdentifier);
    }
  }

  #observeSubagent(event: ServiceEvent, rootIdentifier: string): void {
    switch (event.kind) {
      case "started":
      case "succeeded":
      case "failed":
      case "interrupted": {
        const isRunning = event.kind === "started";
        this.#change(rootIdentifier, (session) => ({
          ...session,
          runningSubagents: withMember(
            session.runningSubagents,
            event.sessionIdentifier,
            isRunning,
          ),
        }));
        return;
      }
      default:
        this.#observeRequest(event, rootIdentifier);
    }
  }

  #observeRequest(event: ServiceEvent, rootIdentifier: string): void {
    if (event.kind === "permissionAsked") {
      this.#change(rootIdentifier, (session) => session, true);
      if (this.#requests.count >= mostRequestsPending) {
        this.#leaveToOpencode(rootIdentifier, `permission ${event.requestIdentifier}`);
        return;
      }
      void this.#requests
        .askPermission(
          rootIdentifier,
          event.sessionIdentifier,
          event.requestIdentifier,
          [event.action, ...event.resources].join(" "),
        )
        .then((ending) => {
          if (ending === "left") {
            this.#leaveToOpencode(rootIdentifier, `permission ${event.requestIdentifier}`);
          }
        });
      return;
    }
    if (event.kind !== "formCreated") {
      return;
    }
    this.#change(rootIdentifier, (session) => session, true);
    const question = event.question;
    if (question === undefined || this.#requests.count >= mostRequestsPending) {
      this.#leaveToOpencode(rootIdentifier, `form ${event.formIdentifier}`);
      return;
    }
    void this.#requests
      .askQuestion(rootIdentifier, event.sessionIdentifier, event.formIdentifier, question)
      .then((ending) => {
        if (ending === "left") {
          this.#leaveToOpencode(rootIdentifier, `form ${event.formIdentifier}`);
        }
      });
  }

  #leaveToOpencode(rootIdentifier: string, waitIdentifier: string): void {
    this.#change(rootIdentifier, (session) => ({
      ...session,
      status: "requires_action",
      waitsLeftToOpencode: withMember(session.waitsLeftToOpencode, waitIdentifier, true),
    }));
  }

  #answeredInOpencode(waitIdentifier: string): void {
    for (const [rootIdentifier, session] of Array.from(this.#sessions)) {
      if (session.waitsLeftToOpencode.has(waitIdentifier)) {
        this.#change(rootIdentifier, (current) => {
          const waitsLeftToOpencode = withMember(
            current.waitsLeftToOpencode,
            waitIdentifier,
            false,
          );
          return {
            ...current,
            status:
              current.status === "requires_action" && waitsLeftToOpencode.size === 0
                ? "working"
                : current.status,
            waitsLeftToOpencode,
          };
        });
      }
    }
  }

  #change(
    sessionIdentifier: string,
    change: (session: TrackedSession) => TrackedSession,
    canStart = false,
  ): void {
    const before =
      this.#sessions.get(sessionIdentifier) ??
      (canStart ? this.#start(sessionIdentifier) : undefined);
    if (before === undefined) {
      return;
    }
    this.#names.observe(sessionIdentifier, {
      folder: this.#lineages.get(sessionIdentifier)?.directory,
    });
    const after = change(before);
    this.#sessions.delete(sessionIdentifier);
    this.#sessions.set(sessionIdentifier, after);
    if (after.status !== before.status) {
      this.#host.updateSession(sessionIdentifier, after.status);
    }
    if (after.steps !== before.steps) {
      this.#host.reportPlan(sessionIdentifier, planOf(after.steps));
      if (after.status === "working" && toolInUseOf(after.steps) !== toolInUseOf(before.steps)) {
        this.#host.reportActivity(sessionIdentifier, toolInUseOf(after.steps));
      }
    }
    if (after.runningSubagents.size !== before.runningSubagents.size) {
      this.#host.reportSubagents(sessionIdentifier, after.runningSubagents.size);
    }
  }

  #start(sessionIdentifier: string): TrackedSession {
    if (this.#sessions.size >= mostSessionsKept) {
      const leastRecentlyActive = this.#sessions.keys().next().value;
      if (leastRecentlyActive !== undefined) {
        this.#close(leastRecentlyActive);
      }
    }
    this.#host.startSession({ sessionId: sessionIdentifier, agentId: this.#agentIdentifier });
    const session: TrackedSession = {
      status: "working",
      steps: [],
      runningSubagents: new Set(),
      waitsLeftToOpencode: new Set(),
    };
    this.#sessions.set(sessionIdentifier, session);
    return session;
  }

  async #rootOf(sessionIdentifier: string): Promise<string | undefined> {
    let identifier = sessionIdentifier;
    for (let depth = 0; depth < deepestLineage; depth += 1) {
      const lineage = await this.#lineageOf(identifier);
      if (lineage === undefined) {
        return undefined;
      }
      if (lineage.parentIdentifier === undefined || lineage.parentIdentifier === identifier) {
        return identifier;
      }
      identifier = lineage.parentIdentifier;
    }
    return identifier;
  }

  async #lineageOf(sessionIdentifier: string): Promise<SessionLineage | undefined> {
    const known = this.#lineages.get(sessionIdentifier);
    if (known !== undefined || this.#sessions.has(sessionIdentifier)) {
      return known ?? { parentIdentifier: undefined, directory: undefined };
    }
    const described = await this.#service.describe(sessionIdentifier);
    if (described !== undefined) {
      this.#remember(sessionIdentifier, described);
    }
    return described;
  }

  #remember(sessionIdentifier: string, lineage: SessionLineage): void {
    if (this.#lineages.size >= mostLineagesKept) {
      const oldest = this.#lineages.keys().next().value;
      if (oldest !== undefined) {
        this.#lineages.delete(oldest);
      }
    }
    this.#lineages.set(sessionIdentifier, {
      parentIdentifier: lineage.parentIdentifier,
      directory:
        lineage.directory !== undefined && lineage.directory.length <= longestDirectory
          ? lineage.directory
          : undefined,
    });
  }

  #forget(sessionIdentifier: string): void {
    const parentIdentifier = this.#lineages.get(sessionIdentifier)?.parentIdentifier;
    this.#lineages.delete(sessionIdentifier);
    this.#requests.settleEverythingOf(sessionIdentifier);
    if (this.#sessions.has(sessionIdentifier)) {
      this.#close(sessionIdentifier);
      return;
    }
    for (const [rootIdentifier, session] of Array.from(this.#sessions)) {
      if (session.runningSubagents.has(sessionIdentifier) || rootIdentifier === parentIdentifier) {
        this.#change(rootIdentifier, (current) => ({
          ...current,
          runningSubagents: withMember(current.runningSubagents, sessionIdentifier, false),
        }));
      }
    }
  }

  #close(sessionIdentifier: string): void {
    this.#requests.settleEverythingOf(sessionIdentifier);
    this.#names.forget(sessionIdentifier);
    if (this.#sessions.delete(sessionIdentifier)) {
      this.#host.closeSession(sessionIdentifier);
    }
  }
}

function working(session: TrackedSession): TrackedSession {
  const isANewTurn = session.status === "completed" || session.status === "failed";
  return {
    ...session,
    status: session.status === "requires_action" ? session.status : "working",
    steps: isANewTurn ? [] : session.steps,
  };
}

function finished(session: TrackedSession, status: SessionStatus): TrackedSession {
  return {
    ...session,
    status,
    steps: withEveryStepEnded(session.steps),
    runningSubagents: new Set(),
    waitsLeftToOpencode: new Set(),
  };
}

function withMember(
  set: ReadonlySet<string>,
  member: string,
  isMember: boolean,
): ReadonlySet<string> {
  if (set.has(member) === isMember) {
    return set;
  }
  const changed = new Set(set);
  if (isMember) {
    changed.add(member);
  } else {
    changed.delete(member);
  }
  return changed;
}
