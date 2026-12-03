import { request } from "node:http";

type Event = Record<string, unknown>;

interface Context {
  readonly cwd: string;
  readonly sessionManager: { getSessionId(): string };
}

interface Pi {
  on(name: string, handler: (event: Event, context: Context) => void): void;
}

const socketPath = `${process.env.HOME}/Library/Application Support/Blossom/pi/socket`;
const millisecondsAPostMayTake = 1000;
const mostPostsWaiting = 256;
const longestPromptSent = 4096;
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
const postsWaiting: string[] = [];
let isPosting = false;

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
  ui_prompt_start: () => ({}),
  ui_prompt_end: () => ({}),
  agent_settled: () => ({}),
  session_shutdown: (event) => ({ reason: event.reason }),
};

export default function blossom(pi: Pi): void {
  for (const [name, fieldsOf] of Object.entries(fieldsSent)) {
    pi.on(name, (event, context) => queue(name, () => fieldsOf(event), context));
  }
}

function queue(name: string, fields: () => Event, context: Context): void {
  try {
    const body = JSON.stringify({
      event: name,
      session: context.sessionManager.getSessionId(),
      folder: context.cwd,
      ...fields(),
    });
    if (postsWaiting.length >= mostPostsWaiting) {
      postsWaiting.shift();
    }
    postsWaiting.push(body);
    if (!isPosting) {
      postTheNext();
    }
  } catch {
    return;
  }
}

function postTheNext(): void {
  for (let body = postsWaiting.shift(); body !== undefined; body = postsWaiting.shift()) {
    if (posted(body)) {
      isPosting = true;
      return;
    }
  }
  isPosting = false;
}

function posted(body: string): boolean {
  try {
    let hasEnded = false;
    const end = (): void => {
      if (!hasEnded) {
        hasEnded = true;
        clearTimeout(patience);
        postTheNext();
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
        response.on("error", end);
        response.on("end", end);
        response.resume();
      },
    );
    const patience = setTimeout(() => {
      outgoing.destroy();
      end();
    }, millisecondsAPostMayTake);
    patience.unref();
    outgoing.on("error", end);
    outgoing.on("close", end);
    outgoing.end(body);
    return true;
  } catch {
    return false;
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
