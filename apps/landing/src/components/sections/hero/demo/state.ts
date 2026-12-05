import type { Status } from "@/components/notch/status";
import type { Preferences } from "./preferences";
import { type AgentKey, autoplay, type Request, stories, type Story } from "./story";

export type Session = {
  story: Story;
  status: Status;
  phase: number;
  nextAt: number;
  startedAt: number;
  steps: readonly string[];
  output: readonly string[];
  request: Request | undefined;
  requestedAt: number;
  isPostponed: boolean;
};

type Panel = { kind: "none" } | { kind: "peek" } | { kind: "detail"; agent: AgentKey };

type Toast = { agent: AgentKey; status: "done" | "failed" };

export type DemoState = {
  clock: number;
  sessions: readonly Session[];
  toasts: readonly Toast[];
  toastUntil: number;
  panel: Panel;
  isAutoplaying: boolean;
};

export type DemoAction =
  | { type: "tick" }
  | { type: "launch"; agent: AgentKey }
  | { type: "answer"; agent: AgentKey; answer: string }
  | { type: "postpone"; agent: AgentKey }
  | { type: "open"; panel: Panel }
  | { type: "clear" };

export type Mode =
  | { kind: "hardware" }
  | { kind: "ear" }
  | { kind: "live"; session: Session; others: number }
  | { kind: "toast"; session: Session }
  | { kind: "peek" }
  | { kind: "detail"; session: Session }
  | { kind: "request"; session: Session; waiting: readonly Session[] };

const toastSeconds = 3;

const lastLaunch = Math.max(...autoplay.map((launch) => launch.at));

export const initialState: DemoState = {
  clock: 0,
  sessions: [],
  toasts: [],
  toastUntil: 0,
  panel: { kind: "none" },
  isAutoplaying: true,
};

function storyOf(agent: AgentKey): Story {
  const story = stories.find((candidate) => candidate.agent === agent);
  if (story === undefined) {
    throw new Error(`The demo has no story for ${agent}`);
  }
  return story;
}

function started(agent: AgentKey, clock: number): Session {
  const story = storyOf(agent);
  return {
    story,
    status: "working",
    phase: 0,
    nextAt: clock + (story.phases[0]?.after ?? 1),
    startedAt: clock,
    steps: [],
    output: [],
    request: undefined,
    requestedAt: 0,
    isPostponed: false,
  };
}

function scheduled(session: Session, clock: number): Session {
  const phase = session.phase + 1;
  return { ...session, phase, nextAt: clock + (session.story.phases[phase]?.after ?? 1) };
}

function advanced(session: Session, clock: number): { session: Session; toast?: Toast } {
  const phase = session.story.phases[session.phase];
  if (session.status !== "working" || phase === undefined || session.nextAt > clock) {
    return { session };
  }
  if (phase.kind === "step") {
    return {
      session: scheduled(
        {
          ...session,
          steps: [...session.steps, phase.step],
          output: [...session.output, phase.output],
        },
        clock,
      ),
    };
  }
  if (phase.kind === "request") {
    return {
      session: {
        ...session,
        status: "needs",
        request: phase.request,
        requestedAt: clock,
        isPostponed: false,
      },
    };
  }
  return {
    session: {
      ...session,
      status: phase.outcome,
      phase: session.phase + 1,
      output: [...session.output, phase.output],
    },
    toast: { agent: session.story.agent, status: phase.outcome },
  };
}

function ticked(state: DemoState): DemoState {
  const clock = state.clock + 1;
  const hasExpired = state.toasts.length > 0 && clock >= state.toastUntil;
  const remaining = hasExpired ? state.toasts.slice(1) : state.toasts;
  const raised: Toast[] = [];
  const sessions = state.sessions.map((session) => {
    const result = advanced(session, clock);
    if (result.toast !== undefined) {
      raised.push(result.toast);
    }
    return result.session;
  });
  const launches = state.isAutoplaying
    ? autoplay.filter((launch) => launch.at === clock).map((launch) => launch.agent)
    : [];
  const isNewToastShown = hasExpired || (state.toasts.length === 0 && raised.length > 0);
  return {
    ...state,
    clock,
    sessions: launches.reduce(
      (current, agent) => withLaunch(current, agent, clock),
      sessions as readonly Session[],
    ),
    toasts: [...remaining, ...raised],
    toastUntil: isNewToastShown ? clock + toastSeconds : state.toastUntil,
    isAutoplaying: state.isAutoplaying && clock < lastLaunch,
  };
}

function withLaunch(
  sessions: readonly Session[],
  agent: AgentKey,
  clock: number,
): readonly Session[] {
  const existing = sessions.find((session) => session.story.agent === agent);
  if (existing === undefined) {
    return [...sessions, started(agent, clock)];
  }
  if (existing.status === "working" || existing.status === "needs") {
    return sessions;
  }
  return sessions.map((session) => (session === existing ? started(agent, clock) : session));
}

function answered(session: Session, answer: string, clock: number): Session {
  const isRejected = answer === "reject";
  const note = isRejected ? "rejected in the notch, trying another way" : `${answer} in the notch`;
  return scheduled(
    {
      ...session,
      status: "working",
      request: undefined,
      output: [...session.output, note],
    },
    clock,
  );
}

export function reduce(state: DemoState, action: DemoAction): DemoState {
  switch (action.type) {
    case "tick":
      return ticked(state);
    case "launch":
      return { ...state, sessions: withLaunch(state.sessions, action.agent, state.clock) };
    case "answer":
      return {
        ...state,
        panel: { kind: "none" },
        sessions: state.sessions.map((session) =>
          session.story.agent === action.agent
            ? answered(session, action.answer, state.clock)
            : session,
        ),
      };
    case "postpone":
      return {
        ...state,
        panel: { kind: "none" },
        sessions: state.sessions.map((session) =>
          session.story.agent === action.agent ? { ...session, isPostponed: true } : session,
        ),
      };
    case "open":
      return { ...state, panel: action.panel };
    case "clear":
      return {
        ...state,
        panel: { kind: "none" },
        sessions: state.sessions.filter(
          (session) => session.status === "working" || session.status === "needs",
        ),
      };
  }
}

const urgency: Record<Status, number> = { needs: 0, failed: 1, done: 2, working: 3 };

export function badgeOf(sessions: readonly Session[]): Status | undefined {
  const urgent = sessions.toSorted(
    (first, second) => urgency[first.status] - urgency[second.status],
  )[0];
  return urgent === undefined || urgent.status === "working" ? undefined : urgent.status;
}

export function modeOf(state: DemoState, preferences: Preferences): Mode {
  const pending = state.sessions
    .filter((session) => session.request !== undefined)
    .toSorted((first, second) => first.requestedAt - second.requestedAt);
  const first = pending[0];
  if (state.panel.kind === "detail") {
    const agent = state.panel.agent;
    const session = state.sessions.find((candidate) => candidate.story.agent === agent);
    if (session !== undefined) {
      return session.request !== undefined
        ? { kind: "request", session, waiting: pending.filter((other) => other !== session) }
        : { kind: "detail", session };
    }
  }
  const unanswered = pending.find((session) => !session.isPostponed);
  const shown = state.panel.kind === "peek" ? (unanswered ?? first) : unanswered;
  if (shown !== undefined) {
    return { kind: "request", session: shown, waiting: pending.filter((other) => other !== shown) };
  }
  if (state.panel.kind === "peek" && state.sessions.length > 0) {
    return { kind: "peek" };
  }
  if (preferences.hidesUntilNeeded) {
    return pending.length > 0 ? { kind: "ear" } : { kind: "hardware" };
  }
  const toast = state.toasts[0];
  const toasted = state.sessions.find((session) => session.story.agent === toast?.agent);
  if (toasted !== undefined) {
    return { kind: "toast", session: toasted };
  }
  const working = state.sessions
    .filter((session) => session.status === "working")
    .toSorted((earlier, later) => earlier.startedAt - later.startedAt);
  const live = working[0];
  if (live !== undefined) {
    return { kind: "live", session: live, others: working.length - 1 };
  }
  return state.sessions.length > 0 ? { kind: "ear" } : { kind: "hardware" };
}

export function elapsed(seconds: number): string {
  const minutes = Math.floor(seconds / 60);
  return `${minutes}:${String(seconds % 60).padStart(2, "0")}`;
}
