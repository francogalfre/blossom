import { terminalCapture, terminalHeaders } from "../hook/terminal.ts";

export interface HookCommands {
  socket: string;
  guard: string;
  process: string;
  secondsADecisionIsAwaited: number;
}

export interface HookOfAnEvent {
  event: string;
  awaitsADecision?: boolean;
  findsTheTerminal?: boolean;
  ignoresTermination?: boolean;
}

interface CommandHook {
  type: "command";
  command: string;
  timeout?: number;
}

const secondsTheAgentWaitsPastTheHook = 5;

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
  const headers = hook.findsTheTerminal
    ? `--header "Blossom-Process: \${process-}" ${terminalHeaders}`
    : '--header "Blossom-Process: ${process-}"';
  const post = `/usr/bin/curl -q ${bounds} --unix-socket ${socket} ${headers} --json @- http://localhost/`;
  return `${trap}${commands.guard}{ ${commands.process}${capture}${post}; } || /usr/bin/true`;
}
