import { request } from "node:http";

type Event = Record<string, unknown>;

interface Input {
  readonly directory: string;
}

interface Hooks {
  event(input: { readonly event: Event }): undefined;
  "chat.message"(input: Event, output: { readonly parts: readonly unknown[] }): undefined;
}

const socketPath = `${process.env.HOME}/Library/Application Support/Blossom/mimo/socket`;
const millisecondsAPostMayTake = 1000;
const mostPostsWaiting = 256;
const mostRemembered = 256;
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
const parents = new Map<string, string>();
const callsRunning = new Set<string>();
let isPosting = false;

export default function blossom(input: Input): Hooks {
  return {
    event: (published) => {
      try {
        report(published.event, input);
      } catch {
        return undefined;
      }
      return undefined;
    },
    "chat.message": (message, created) => {
      try {
        const prompt = created.parts.find(
          (part) => isRecord(part) && part.type === "text" && part.synthetic !== true,
        );
        queue("input", textOf(message.sessionID), input, {
          prompt: isRecord(prompt) ? textOf(prompt.text)?.slice(0, longestPromptSent) : undefined,
          terminal: terminal(),
        });
      } catch {
        return undefined;
      }
      return undefined;
    },
  };
}

function report(event: Event, input: Input): void {
  const properties = isRecord(event.properties) ? event.properties : {};
  const session = textOf(properties.sessionID);
  switch (event.type) {
    case "session.created":
      remember(properties.info);
      return;
    case "session.status":
      reportStatus(session, properties.status, input);
      return;
    case "message.part.updated":
      reportPart(properties.part, input);
      return;
    case "permission.asked":
      queue("tool_approval_requested", rootOf(session), input, {
        call: properties.id,
        tool: properties.permission,
      });
      return;
    case "question.asked":
      queue("tool_approval_requested", rootOf(session), input, { call: properties.id });
      return;
    case "permission.replied":
    case "question.replied":
    case "question.rejected":
      queue("tool_approval_resolved", rootOf(session), input, { call: properties.requestID });
      return;
    case "session.deleted":
      queue("session_shutdown", session, input, {});
      return;
  }
}

function remember(info: unknown): void {
  if (!isRecord(info) || typeof info.id !== "string" || typeof info.parentID !== "string") {
    return;
  }
  if (parents.size >= mostRemembered) {
    parents.delete(parents.keys().next().value ?? "");
  }
  parents.set(info.id, rootOf(info.parentID) ?? info.parentID);
}

function reportStatus(session: string | undefined, status: unknown, input: Input): void {
  const type = isRecord(status) ? status.type : undefined;
  if (type === "busy") {
    queue("agent_start", session, input, {});
  } else if (type === "idle") {
    queue("agent_end", session, input, {});
  }
}

function reportPart(part: unknown, input: Input): void {
  if (!isRecord(part) || part.type !== "tool" || typeof part.callID !== "string") {
    return;
  }
  const state = isRecord(part.state) ? part.state : {};
  const session = textOf(part.sessionID);
  if (state.status === "running" && !callsRunning.has(part.callID)) {
    if (callsRunning.size >= mostRemembered) {
      callsRunning.delete(callsRunning.values().next().value ?? "");
    }
    callsRunning.add(part.callID);
    queue("tool_execution_start", session, input, {
      call: part.callID,
      tool: part.tool,
      path: isRecord(state.input) ? textOf(state.input.file_path) : undefined,
    });
  } else if (
    (state.status === "completed" || state.status === "error") &&
    callsRunning.delete(part.callID)
  ) {
    queue("tool_execution_end", session, input, {
      call: part.callID,
      tool: part.tool,
      failed: state.status === "error",
    });
  }
}

function rootOf(session: string | undefined): string | undefined {
  return session === undefined ? undefined : (parents.get(session) ?? session);
}

function queue(name: string, session: string | undefined, input: Input, fields: Event): void {
  if (session === undefined || parents.has(session)) {
    return;
  }
  const body = JSON.stringify({ event: name, session, folder: input.directory, ...fields });
  if (postsWaiting.length >= mostPostsWaiting) {
    postsWaiting.shift();
  }
  postsWaiting.push(body);
  if (!isPosting) {
    postTheNext();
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

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function textOf(value: unknown): string | undefined {
  return typeof value === "string" ? value : undefined;
}
