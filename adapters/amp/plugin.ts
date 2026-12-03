import { request } from "node:http";

type Event = Record<string, unknown>;

interface Amp {
  readonly system: { readonly workspaceRoot: { toString(): string } | null };
  on(name: string, handler: (event: Event) => object | undefined): void;
}

const socketPath = `${process.env.HOME}/Library/Application Support/Blossom/amp/socket`;
const millisecondsAPostMayTake = 1000;
const mostPostsWaiting = 256;
const longestPromptSent = 4096;
const schemeOfAFile = "file:";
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

export default function blossom(amp: Amp): void {
  amp.on("agent.start", (event) => {
    queue(
      "input",
      event,
      () => ({ prompt: textOf(event.message)?.slice(0, longestPromptSent), terminal: terminal() }),
      amp,
    );
    return {};
  });
  amp.on("agent.end", (event) => {
    queue("agent_end", event, () => ({}), amp);
    return undefined;
  });
}

function queue(name: string, event: Event, fields: () => Event, amp: Amp): void {
  try {
    const thread = event.thread;
    const body = JSON.stringify({
      event: name,
      session:
        typeof thread === "object" && thread !== null && "id" in thread ? thread.id : undefined,
      folder: folderOf(amp.system.workspaceRoot?.toString()),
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

function folderOf(address: string | undefined): string | undefined {
  const location = address === undefined ? undefined : URL.parse(address);
  return location?.protocol === schemeOfAFile ? decodeURIComponent(location.pathname) : undefined;
}

function textOf(value: unknown): string | undefined {
  return typeof value === "string" ? value : undefined;
}
