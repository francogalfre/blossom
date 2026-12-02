import { afterEach, beforeEach, expect, test } from "bun:test";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { RolloutLimits } from "../source/limits/rollout.ts";

let folder: string;

beforeEach(async () => {
  folder = await mkdtemp(join(tmpdir(), "rollout-"));
});

afterEach(async () => {
  await rm(folder, { recursive: true, force: true });
});

function count(rateLimits: object | null): string {
  return JSON.stringify({
    timestamp: "2026-12-01T09:00:05.100Z",
    type: "event_msg",
    payload: { type: "token_count", info: null, rate_limits: rateLimits },
  });
}

function snapshot(limitIdentifier: string | null, primary: number, secondary: number): object {
  return {
    limit_id: limitIdentifier,
    limit_name: null,
    primary: { used_percent: primary, window_minutes: 300, resets_at: 1796131800 },
    secondary: { used_percent: secondary, window_minutes: 10080, resets_at: 1796428800 },
    credits: null,
    plan_type: "plus",
    rate_limit_reached_type: null,
  };
}

async function rollout(lines: string[]): Promise<string> {
  const path = join(folder, "rollout.jsonl");
  await writeFile(path, `${lines.join("\n")}\n`);
  return path;
}

test("the limits are those of the last count of the main bucket in the transcript", async () => {
  const limits = new RolloutLimits(1_048_576);
  limits.remember(
    await rollout([
      count(snapshot("codex", 10, 2)),
      '{"timestamp":"2026-12-01T09:00:06.000Z","type":"turn_context","payload":{"cwd":"/project"}}',
      count(snapshot("codex", 42, 12.5)),
      count(snapshot("codex_other", 90, 90)),
      count(null),
    ]),
  );

  expect(await limits.read()).toEqual({
    status: "read",
    windows: [
      { bucket: "codex", usedPercent: 42, windowMinutes: 300, resetsAt: 1796131800 },
      { bucket: "codex", usedPercent: 12.5, windowMinutes: 10080, resetsAt: 1796428800 },
    ],
  });
});

test("a count without a bucket is of the main one", async () => {
  const limits = new RolloutLimits(1_048_576);
  limits.remember(await rollout([count(snapshot(null, 7, 3))]));

  const reading = await limits.read();

  expect(reading.status === "read" ? reading.windows.map((window) => window.bucket) : []).toEqual([
    "codex",
    "codex",
  ]);
});

test("nothing is read before a hook names a transcript, or from a relative path", async () => {
  const limits = new RolloutLimits(1_048_576);
  expect(await limits.read()).toEqual({ status: "unavailable" });

  limits.remember("rollout.jsonl");
  expect(await limits.read()).toEqual({ status: "unavailable" });
});

test("a transcript without limits has none to read, and one that is gone fails", async () => {
  const limits = new RolloutLimits(1_048_576);
  const path = await rollout([count(null)]);
  limits.remember(path);
  expect(await limits.read()).toEqual({ status: "unavailable" });

  await rm(path);
  expect(await limits.read()).toEqual({ status: "failed" });
});

test("only the end of a long transcript is read", async () => {
  const limits = new RolloutLimits(64);
  limits.remember(await rollout([count(snapshot("codex", 42, 12.5)), "x".repeat(128)]));

  expect(await limits.read()).toEqual({ status: "unavailable" });
});
