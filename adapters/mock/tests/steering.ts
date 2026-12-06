import { describe, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type {
  Host,
  PermissionOutcome,
  QuestionOutcome,
  SessionStarted,
  SessionStatus,
} from "@blossom/adapter";
import { Steering } from "../source/steering.ts";
import { narrate } from "../source/turn.ts";

class RecordingHost implements Host {
  readonly sent: string[] = [];
  readonly named: string[] = [];

  startSession(session: SessionStarted): void {
    this.sent.push(`started ${session.sessionId}`);
  }

  updateSession(sessionId: string, status: SessionStatus): void {
    this.sent.push(`${status} ${sessionId}`);
  }

  nameSession(sessionId: string, title?: string, branch?: string, project?: string): void {
    this.named.push(`${sessionId} ${project ?? "-"} ${branch ?? "-"} ${title ?? "-"}`);
  }

  reportActivity(): void {}

  updateStages(): void {}

  reportSubagents(): void {}

  reportContext(): void {}

  reportPlan(): void {}

  reportOutput(sessionId: string, text: string): void {
    this.sent.push(`${text} ${sessionId}`);
  }

  closeSession(sessionId: string): void {
    this.sent.push(`closed ${sessionId}`);
  }

  requestPermission(): Promise<PermissionOutcome> {
    return Promise.resolve({ outcome: "cancelled" });
  }

  askQuestion(): Promise<QuestionOutcome> {
    return Promise.resolve({ outcome: "cancelled" });
  }
}

function steered(): { steering: Steering; host: RecordingHost } {
  const steering = new Steering();
  const host = new RecordingHost();
  steering.attach(host);
  return { steering, host };
}

describe("cancelling a turn", () => {
  test("stops a turn the mock plays by itself and completes its session", async () => {
    const { steering, host } = steered();
    narrate(
      host,
      {
        sessionId: "claude-session",
        beats: [
          { afterMilliseconds: 0, output: "first" },
          { afterMilliseconds: 50, output: "second" },
        ],
      },
      steering.working("claude-session"),
    );
    await Bun.sleep(10);

    await steering.cancelTurn({ sessionId: "claude-session", isPromptAborted: false });
    await Bun.sleep(100);

    expect(host.sent).toEqual(["first claude-session", "completed claude-session"]);
  });

  test("leaves a turn that a prompt of blossom started to the prompt", async () => {
    const { steering, host } = steered();

    await steering.cancelTurn({ sessionId: "claude-owned-1", isPromptAborted: true });

    expect(host.sent).toEqual([]);
  });
});

test("a session started in a worktree is named after its repository and its branch", async () => {
  const { steering, host } = steered();
  const root = mkdtempSync("/tmp/blossom");
  const repository = join(root, "code", "blossom");
  const gitFolder = join(repository, ".git");
  const linked = join(gitFolder, "worktrees", "fix-the-tests");
  const worktree = join(root, "code", "blossom.worktrees", "fix-the-tests");
  mkdirSync(linked, { recursive: true });
  mkdirSync(worktree, { recursive: true });
  writeFileSync(join(gitFolder, "HEAD"), "ref: refs/heads/main\n");
  writeFileSync(join(linked, "HEAD"), "ref: refs/heads/blossom/fix-the-tests\n");
  writeFileSync(join(linked, "commondir"), "../..\n");
  writeFileSync(join(worktree, ".git"), `gitdir: ${linked}\n`);

  await steering.newSession({ agentId: "claude", cwd: worktree, approval: "ask_before_edits" });
  rmSync(root, { recursive: true });

  expect(host.named).toEqual(["claude-owned-1 blossom - blossom/fix-the-tests"]);
});

test("stopping closes the sessions the mock started", async () => {
  const { steering, host } = steered();
  const folder = mkdtempSync("/tmp/blossom");
  await steering.newSession({ agentId: "claude", cwd: folder, approval: "ask_before_edits" });
  await steering.newSession({ agentId: "claude", cwd: folder, approval: "ask_before_edits" });
  rmSync(folder, { recursive: true });

  await steering.stop();

  expect(host.sent).toEqual([
    "started claude-owned-1",
    "started claude-owned-2",
    "closed claude-owned-1",
    "closed claude-owned-2",
  ]);
});

test("the mock closes the sessions it started when the host closes its input", async () => {
  const folder = mkdtempSync("/tmp/blossom");
  const mock = Bun.spawn(["bun", "run", join(import.meta.dir, "..", "source", "main.ts"), "1"], {
    stdin: "pipe",
    stdout: "pipe",
    stderr: "ignore",
  });
  const lines = (async function* read(): AsyncGenerator<string> {
    let buffered = "";
    for await (const chunk of mock.stdout.pipeThrough(new TextDecoderStream())) {
      buffered += chunk;
      const complete = buffered.split("\n");
      buffered = complete.pop() ?? "";
      yield* complete;
    }
  })();
  const send = (message: object): void => {
    void mock.stdin.write(`${JSON.stringify(message)}\n`);
    void mock.stdin.flush();
  };
  const until = async (wanted: (line: string) => boolean): Promise<string[]> => {
    const seen: string[] = [];
    for (let next = await lines.next(); next.done !== true; next = await lines.next()) {
      seen.push(next.value);
      if (wanted(next.value)) {
        return seen;
      }
    }
    return seen;
  };

  send({ jsonrpc: "2.0", id: 0, method: "initialize", params: { protocolVersion: 1 } });
  await until((line) => line.includes('"id":0'));
  send({
    jsonrpc: "2.0",
    id: 1,
    method: "session/new",
    params: { agentId: "claude", cwd: folder, approval: "ask_before_edits" },
  });
  await until((line) => line.includes('"id":1'));
  void mock.stdin.end();
  const afterTheInput = await until((line) => line.includes('"method":"session/closed"'));
  rmSync(folder, { recursive: true });

  expect(afterTheInput.at(-1)).toBe(
    '{"jsonrpc":"2.0","method":"session/closed","params":{"sessionId":"claude-owned-1"}}',
  );
  expect(await mock.exited).toBe(0);
});
