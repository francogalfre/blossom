import type { SessionTerminal } from "../protocol/session.ts";

interface Captured {
  header: string;
  variable: string;
}

const prefixOfTheHeaders = "Blossom-";
const mostProcesses = 16;
const largestProcess = 0xff_ff_ff_ff;
const device = /^tty[a-z0-9]{1,16}$/u;
const process = /^[1-9]\d{0,9}$/u;
const identifier = /^[A-Za-z0-9._:%@,+=-]{1,128}$/u;
const bundleIdentifier = /^[A-Za-z0-9.-]{1,128}$/u;
const socket = /^\/[A-Za-z0-9._/@+=,-]{0,255}$/u;
const prefixOfAUnixAddress = "unix:";
const separatorOfTmux = ",";
const answerOfZed = "true";

const captured: Captured[] = [
  { header: "Terminal-Program", variable: "TERM_PROGRAM" },
  { header: "Terminal-Bundle", variable: "__CFBundleIdentifier" },
  { header: "Iterm-Session", variable: "ITERM_SESSION_ID" },
  { header: "Tmux", variable: "TMUX" },
  { header: "Tmux-Pane", variable: "TMUX_PANE" },
  { header: "Wezterm-Pane", variable: "WEZTERM_PANE" },
  { header: "Wezterm-Socket", variable: "WEZTERM_UNIX_SOCKET" },
  { header: "Kitty-Window", variable: "KITTY_WINDOW_ID" },
  { header: "Kitty-Socket", variable: "KITTY_LISTEN_ON" },
  { header: "Zellij", variable: "ZELLIJ" },
  { header: "Zellij-Session", variable: "ZELLIJ_SESSION_NAME" },
  { header: "Zellij-Pane", variable: "ZELLIJ_PANE_ID" },
  { header: "Cmux-Surface", variable: "CMUX_SURFACE_ID" },
  { header: "Zed", variable: "ZED_TERM" },
];
const deviceHeader = "Terminal-Device";
const processesHeader = "Terminal-Processes";
const walked = [deviceHeader, processesHeader];

export const terminalCapture = [
  "blossom_keep() { case ${1-} in *[!A-Za-z0-9._:/%@,+=_-]*) blossom_kept=;; *) case ${#1} in ?|??|1??|2[0-4]?|25[0-6]) blossom_kept=${1-};; *) blossom_kept=;; esac;; esac; };",
  "blossom_process=${PPID-}; blossom_terminal_device=; blossom_terminal_processes=; blossom_depth=;",
  "while case ${blossom_process-}:${blossom_depth-} in :*|0:*|1:*|*[!0-9:x]*|*:xxxxxxxxxxxxxxxx*) /usr/bin/false;; esac; do",
  'blossom_terminal_processes="${blossom_terminal_processes-} ${blossom_process-}";',
  'blossom_line=$(/bin/ps -o ppid= -o tty= -p "${blossom_process-}" 2>/dev/null);',
  'blossom_line=${blossom_line#"${blossom_line%%[! ]*}"}; blossom_line=${blossom_line%"${blossom_line##*[! ]}"};',
  "case ${blossom_terminal_device-}:${blossom_line##* } in :tty*) blossom_terminal_device=${blossom_line##* };; esac;",
  "blossom_process=${blossom_line%% *}; blossom_depth=${blossom_depth-}x;",
  "done;",
  ...captured.map(
    ({ header, variable }) =>
      `blossom_keep "\${${variable}-}"; ${shellName(header)}=\${blossom_kept-};`,
  ),
].join(" ");

export const terminalHeaders = [...walked, ...captured.map(({ header }) => header)]
  .map((header) => `--header "${prefixOfTheHeaders}${header}: \${${shellName(header)}-}"`)
  .join(" ");

export function terminalOf(headers: Headers): SessionTerminal | undefined {
  return terminalRead(
    (header) => headers.get(`${prefixOfTheHeaders}${header}`)?.trim() || undefined,
  );
}

export function terminalOfEnvironment(
  variables: Record<string, unknown>,
  processes: readonly number[],
  terminalDevice: string | undefined,
): SessionTerminal | undefined {
  const variableOf = new Map(captured.map(({ header, variable }) => [header, variable]));
  const walkedValues = new Map([
    [deviceHeader, terminalDevice],
    [processesHeader, processes.join(" ")],
  ]);
  return terminalRead((header) => {
    const variable = variableOf.get(header);
    const value = variable === undefined ? walkedValues.get(header) : variables[variable];
    return typeof value === "string" ? value.trim() || undefined : undefined;
  });
}

function terminalRead(read: (header: string) => string | undefined): SessionTerminal | undefined {
  const kept = (header: string, pattern: RegExp): string | undefined => {
    const value = read(header);
    return value !== undefined && pattern.test(value) ? value : undefined;
  };
  const isInZellij = read("Zellij") !== undefined;
  const terminal: { [Field in keyof SessionTerminal]-?: SessionTerminal[Field] | undefined } = {
    device: deviceOf(kept(deviceHeader, device)),
    processes: processesOf(read(processesHeader)),
    program: kept("Terminal-Program", identifier),
    bundleIdentifier: kept("Terminal-Bundle", bundleIdentifier),
    itermSession: kept("Iterm-Session", identifier),
    tmuxSocket: socketOf(read("Tmux")?.split(separatorOfTmux)[0]),
    tmuxPane: kept("Tmux-Pane", identifier),
    weztermSocket: socketOf(read("Wezterm-Socket")),
    weztermPane: kept("Wezterm-Pane", identifier),
    kittySocket: socketOf(unixPathOf(read("Kitty-Socket"))),
    kittyWindow: kept("Kitty-Window", identifier),
    zellijSession: isInZellij ? kept("Zellij-Session", identifier) : undefined,
    zellijPane: isInZellij ? kept("Zellij-Pane", identifier) : undefined,
    cmuxSurface: kept("Cmux-Surface", identifier),
    zed: read("Zed") === answerOfZed || undefined,
  };
  const known = Object.fromEntries(
    Object.entries(terminal).filter(([, value]) => value !== undefined),
  ) as SessionTerminal;
  return Object.keys(known).length === 0 ? undefined : known;
}

function shellName(header: string): string {
  return `blossom_${header.toLowerCase().replaceAll("-", "_")}`;
}

function deviceOf(name: string | undefined): string | undefined {
  return name === undefined ? undefined : `/dev/${name}`;
}

function processesOf(list: string | undefined): number[] | undefined {
  const processes = (list ?? "")
    .split(/\s+/u)
    .filter((text) => process.test(text))
    .map(Number)
    .filter((number) => number <= largestProcess)
    .slice(0, mostProcesses);
  return processes.length === 0 ? undefined : processes;
}

function unixPathOf(address: string | undefined): string | undefined {
  return address?.startsWith(prefixOfAUnixAddress)
    ? address.slice(prefixOfAUnixAddress.length)
    : undefined;
}

function socketOf(path: string | undefined): string | undefined {
  return path !== undefined && socket.test(path) && !path.split("/").includes("..")
    ? path
    : undefined;
}
