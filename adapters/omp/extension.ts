import { type ClientRequest, request } from "node:http";

type Event = Record<string, unknown>;

interface Context {
  readonly cwd: string;
  readonly sessionManager: { getSessionId(): string };
  readonly agent?: { readonly kind: string };
  resolvePlanReview(reviewId: string, choice: string, input?: { feedback: string }): boolean;
}

interface OhMyPi {
  on(name: string, handler: (event: Event, context: Context) => void): void;
}

const socketPath = `${process.env.HOME}/Library/Application Support/Blossom/omp/socket`;
const millisecondsAPostMayTake = 1000;
const millisecondsAReviewMayWait = 16 * 60 * 1000;
const mostPostsWaiting = 256;
const longestPromptSent = 4096;
const largestAnswer = 16_384;
const kindOfASubagent = "sub";
const variablesOfTheTerminal = [
  "TERM_PROGRAM",
  "__CFBundleIdentifier",
  "ITERM_SESSION_ID",
  "TMUX",
  "TMUX_PANE",
  "WEZTERM_PANE",
  "WEZTERM_UNIX_SOCKET",
  "KITTY_WINDOW_ID",
  "KITTY_LISTEN_ON",
  "ZELLIJ",
  "ZELLIJ_SESSION_NAME",
  "ZELLIJ_PANE_ID",
  "CMUX_SURFACE_ID",
  "ZED_TERM",
];
const postsWaiting: Post[] = [];
const reviewsWaiting = new Map<string, ClientRequest>();
let isPosting = false;

interface Post {
  readonly body: string;
  readonly reviewIdentifier: string | undefined;
  readonly context: Context;
}

const fieldsSent: Record<string, (event: Event) => Event> = {
  input: (event) => ({
    prompt: textOf(event.text)?.slice(0, longestPromptSent),
    terminal: terminal(),
  }),
  agent_start: () => ({}),
  tool_execution_start: (event) => ({
    call: event.toolCallId,
    tool: event.toolName,
    path: pathOf(event.args),
  }),
  tool_execution_end: (event) => ({
    call: event.toolCallId,
    tool: event.toolName,
    failed: event.isError === true,
  }),
  agent_end: (event) => ({ continues: event.willContinue === true }),
  tool_approval_requested: (event) => ({ call: event.toolCallId, tool: event.toolName }),
  tool_approval_resolved: (event) => ({ call: event.toolCallId, tool: event.toolName }),
  session_switch: () => ({}),
  session_shutdown: () => ({}),
};

export default function blossom(ohMyPi: OhMyPi): void {
  for (const [name, fieldsOf] of Object.entries(fieldsSent)) {
    ohMyPi.on(name, (event, context) => queue(name, () => fieldsOf(event), context, undefined));
  }
  ohMyPi.on("plan_review_requested", (event, context) => {
    const reviewIdentifier = textOf(event.reviewId);
    if (reviewIdentifier !== undefined) {
      queue(
        "plan_review_requested",
        () => ({ review: reviewIdentifier, plan: event.planContent }),
        context,
        reviewIdentifier,
      );
    }
  });
  ohMyPi.on("plan_review_resolved", (event, context) => {
    stopWaitingFor(event.reviewId);
    queue("plan_review_resolved", () => ({ review: event.reviewId }), context, undefined);
  });
}

function queue(
  name: string,
  fields: () => Event,
  context: Context,
  reviewIdentifier: string | undefined,
): void {
  try {
    const body = bodyOf(name, fields, context);
    if (body === undefined) {
      return;
    }
    if (postsWaiting.length >= mostPostsWaiting) {
      postsWaiting.shift();
    }
    postsWaiting.push({ body, reviewIdentifier, context });
    if (!isPosting) {
      postTheNext();
    }
  } catch {
    return;
  }
}

function postTheNext(): void {
  for (let next = postsWaiting.shift(); next !== undefined; next = postsWaiting.shift()) {
    if (next.reviewIdentifier !== undefined) {
      startReview(next.body, next.reviewIdentifier, next.context);
    } else if (posted(next.body, millisecondsAPostMayTake, postTheNext) !== undefined) {
      isPosting = true;
      return;
    }
  }
  isPosting = false;
}

function startReview(body: string, reviewIdentifier: string, context: Context): void {
  const outgoing = posted(body, millisecondsAReviewMayWait, (answer) => {
    reviewsWaiting.delete(reviewIdentifier);
    answerReview(reviewIdentifier, answer, context);
  });
  if (outgoing !== undefined) {
    reviewsWaiting.set(reviewIdentifier, outgoing);
  }
}

function stopWaitingFor(reviewIdentifier: unknown): void {
  try {
    if (typeof reviewIdentifier !== "string") {
      return;
    }
    const queued = postsWaiting.findIndex((post) => post.reviewIdentifier === reviewIdentifier);
    if (queued !== -1) {
      postsWaiting.splice(queued, 1);
    }
    reviewsWaiting.get(reviewIdentifier)?.destroy();
  } catch {
    return;
  }
}

function answerReview(reviewIdentifier: string, answer: string, context: Context): void {
  try {
    const { choice, feedback } = JSON.parse(answer);
    if (choice === "execute") {
      context.resolvePlanReview(reviewIdentifier, choice);
    } else if (choice === "refine" && typeof feedback === "string" && feedback !== "") {
      context.resolvePlanReview(reviewIdentifier, choice, { feedback });
    }
  } catch {
    return;
  }
}

function bodyOf(name: string, fields: () => Event, context: Context): string | undefined {
  return context.agent?.kind === kindOfASubagent
    ? undefined
    : JSON.stringify({
        event: name,
        session: context.sessionManager.getSessionId(),
        folder: context.cwd,
        ...fields(),
      });
}

function posted(
  body: string,
  millisecondsToWait: number,
  ended: (answer: string) => void,
): ClientRequest | undefined {
  try {
    let answer = "";
    let hasEnded = false;
    const end = (): void => {
      if (!hasEnded) {
        hasEnded = true;
        clearTimeout(patience);
        ended(answer);
      }
    };
    const outgoing = request(
      {
        socketPath,
        agent: false,
        method: "POST",
        path: "/",
        headers: { "Content-Type": "application/json", "Blossom-Process": String(process.pid) },
      },
      (response) => {
        response.setEncoding("utf8");
        response.on("data", (chunk: string) => {
          answer = `${answer}${chunk}`.slice(0, largestAnswer);
        });
        response.on("error", end);
        response.on("end", end);
      },
    );
    const patience = setTimeout(() => {
      outgoing.destroy();
      end();
    }, millisecondsToWait);
    patience.unref();
    outgoing.on("error", end);
    outgoing.on("close", end);
    outgoing.end(body);
    return outgoing;
  } catch {
    return undefined;
  }
}

function terminal(): Event {
  const variables = variablesOfTheTerminal.filter(
    (variable) => typeof process.env[variable] === "string",
  );
  return {
    variables: Object.fromEntries(variables.map((variable) => [variable, process.env[variable]])),
    processes: [process.pid, process.ppid],
  };
}

function textOf(value: unknown): string | undefined {
  return typeof value === "string" ? value : undefined;
}

function pathOf(input: unknown): string | undefined {
  return typeof input === "object" && input !== null && "path" in input
    ? textOf(input.path)
    : undefined;
}
