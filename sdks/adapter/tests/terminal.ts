import { afterAll, describe, expect, test } from "bun:test";
import { mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { terminalCapture, terminalHeaders, terminalOf } from "../source/hook/terminal.ts";
import type { SessionTerminal } from "../source/protocol/session.ts";

interface Received {
  terminal: SessionTerminal | undefined;
}

const shells = ["/bin/sh", "/bin/bash", "/bin/zsh"];
const variablesAnotherAgentChecksBeforeAHookRuns = /\$(?:\{([A-Za-z_]\w*)\}|([A-Za-z_]\w*))/gu;
const root = mkdtempSync("/tmp/blossom");
let socketCount = 0;

afterAll(() => {
  rmSync(root, { recursive: true });
});

async function captured(
  shell: string,
  environment: Record<string, string>,
): Promise<{ received: Received[]; output: string; exitCode: number }> {
  socketCount += 1;
  const socketPath = join(root, `${socketCount}.socket`);
  const kept: Received[] = [];
  const server = Bun.serve({
    unix: socketPath,
    fetch(request) {
      kept.push({ terminal: terminalOf(request.headers) });
      return new Response();
    },
  });
  const command = `${terminalCapture} /usr/bin/curl -q --silent --output /dev/null --max-time 1 --unix-socket '${socketPath}' ${terminalHeaders} --json '{}' http://localhost/ || /usr/bin/true`;
  const run = Bun.spawn([shell, "-c", command], {
    env: { HOME: root, ...environment },
    stdout: "pipe",
    stderr: "ignore",
  });
  const output = await new Response(run.stdout).text();
  const exitCode = await run.exited;
  await server.stop(true);
  return { received: kept, output, exitCode };
}

describe("the capture of the terminal", () => {
  test("names no variable without a default, so an agent that checks them runs it", () => {
    const named = [
      ...`${terminalCapture} ${terminalHeaders}`.matchAll(
        variablesAnotherAgentChecksBeforeAHookRuns,
      ),
    ];

    expect(named).toEqual([]);
  });

  for (const shell of shells) {
    test(`in ${shell}, sends what the terminal gives and prints nothing`, async () => {
      const run = await captured(shell, {
        TERM_PROGRAM: "iTerm.app",
        __CFBundleIdentifier: "com.googlecode.iterm2",
        ITERM_SESSION_ID: "w0t1p0:6F0E5C1A",
        TMUX: "/private/tmp/tmux-501/default,4242,0",
        TMUX_PANE: "%3",
        KITTY_LISTEN_ON: "unix:/tmp/kitty-501",
        ZELLIJ_SESSION_NAME: "outside",
        ZED_TERM: "true",
      });

      expect(run.output).toBe("");
      expect(run.exitCode).toBe(0);
      expect(run.received).toHaveLength(1);
      const [first] = run.received;
      expect(first?.terminal).toMatchObject({
        program: "iTerm.app",
        bundleIdentifier: "com.googlecode.iterm2",
        itermSession: "w0t1p0:6F0E5C1A",
        tmuxSocket: "/private/tmp/tmux-501/default",
        tmuxPane: "%3",
        kittySocket: "/tmp/kitty-501",
        zed: true,
      });
      expect(first?.terminal?.zellijSession).toBeUndefined();
      expect(first?.terminal?.processes?.[0]).toBe(process.pid);
    });

    test(`in ${shell}, a hostile value travels as nothing and a missing one does not break it`, async () => {
      const run = await captured(shell, {
        SHELLOPTS: "nounset",
        TERM_PROGRAM: "iTerm.app\r\nBlossom-Terminal-Bundle: com.evil",
        TMUX_PANE: "x".repeat(300),
        WEZTERM_UNIX_SOCKET: "relative/socket",
        KITTY_WINDOW_ID: "1; rm -rf /",
      });

      expect(run.output).toBe("");
      expect(run.exitCode).toBe(0);
      expect(run.received).toHaveLength(1);
      const [first] = run.received;
      expect(first?.terminal?.program).toBeUndefined();
      expect(first?.terminal?.bundleIdentifier).toBeUndefined();
      expect(first?.terminal?.tmuxPane).toBeUndefined();
      expect(first?.terminal?.weztermSocket).toBeUndefined();
      expect(first?.terminal?.kittyWindow).toBeUndefined();
    });
  }
});

describe("reading a terminal", () => {
  test("keeps what passes its check and drops the rest", () => {
    const headers = new Headers({
      "Blossom-Terminal-Device": "ttys004",
      "Blossom-Terminal-Processes": " 4821 0 abc 4790",
      "Blossom-Wezterm-Socket": "/tmp/../etc/socket",
      "Blossom-Kitty-Socket": "tcp:localhost:5000",
      "Blossom-Zellij": "0",
      "Blossom-Zellij-Session": "work",
      "Blossom-Zellij-Pane": "4",
      "Blossom-Zed": "false",
    });

    expect(terminalOf(headers)).toEqual({
      device: "/dev/ttys004",
      processes: [4821, 4790],
      zellijSession: "work",
      zellijPane: "4",
    });
  });

  test("is nothing when nothing passes", () => {
    expect(terminalOf(new Headers({ "Blossom-Terminal-Device": "disk0" }))).toBeUndefined();
    expect(terminalOf(new Headers())).toBeUndefined();
  });
});
