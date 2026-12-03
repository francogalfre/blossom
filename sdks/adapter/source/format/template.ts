import { terminalCapture, terminalHeaders } from "../hook/terminal.ts";

export interface HookCommands {
  socket: string;
  guard: string;
  process: string;
  folder?: string;
  secondsADecisionIsAwaited: number;
}

export interface HookOfAnEvent {
  event: string;
  awaitsADecision?: boolean;
  findsTheTerminal?: boolean;
  ignoresTermination?: boolean;
  isRunOutsideTheAgent?: boolean;
}

interface CommandHook {
  type: "command";
  command: string;
  timeout?: number;
}

const secondsTheAgentWaitsPastTheHook = 5;
const headerOfTheFolder = '--header "Blossom-Folder: ${blossom_folder-}"';

export function hookTemplate(commands: HookCommands, hooks: HookOfAnEvent[]): string {
  const events = Object.fromEntries(
    hooks.map((hook) => [hook.event, [{ hooks: [commandHookOf(commands, hook)] }]]),
  );
  return `${JSON.stringify({ hooks: events }, null, 2)}\n`;
}

function commandHookOf(commands: HookCommands, hook: HookOfAnEvent): CommandHook {
  const command = hookCommandOf(commands, hook);
  return hook.awaitsADecision
    ? {
        type: "command",
        command,
        timeout: commands.secondsADecisionIsAwaited + secondsTheAgentWaitsPastTheHook,
      }
    : { type: "command", command };
}

function hookCommandOf(commands: HookCommands, hook: HookOfAnEvent): string {
  const trap = hook.ignoresTermination ? "trap '' TERM; " : "";
  const capture = hook.findsTheTerminal ? `${terminalCapture} ` : "";
  const bounds = hook.awaitsADecision
    ? `--silent --fail --max-time ${commands.secondsADecisionIsAwaited}`
    : "--silent --output /dev/null --max-time 1";
  const socket = `"$HOME/Library/Application Support/Blossom/${commands.socket}/socket"`;
  const process = hook.isRunOutsideTheAgent ? "" : commands.process;
  const folder = commands.folder === undefined ? "" : folderCaptureOf(commands.folder);
  const headers = [
    ...(hook.isRunOutsideTheAgent ? [] : ['--header "Blossom-Process: ${process-}"']),
    ...(commands.folder === undefined ? [] : [headerOfTheFolder]),
    ...(hook.findsTheTerminal ? [terminalHeaders] : []),
  ];
  const post = [
    "/usr/bin/curl -q",
    bounds,
    "--unix-socket",
    socket,
    ...headers,
    "--json @- http://localhost/",
  ].join(" ");
  return `${trap}${commands.guard}{ ${process}${folder}${capture}${post}; } || /usr/bin/true`;
}

function folderCaptureOf(variable: string): string {
  return [
    `blossom_folder=\${${variable}-};`,
    "case ${blossom_folder-} in /*) ;; *) blossom_folder=;; esac;",
    "case ${blossom_folder-} in *[!A-Za-z0-9._/@,+=:%\\ _-]*) blossom_folder=;; esac;",
    "case ${#blossom_folder} in ?|??|???|10[01]?|102[0-4]) ;; *) blossom_folder=;; esac; ",
  ].join(" ");
}
