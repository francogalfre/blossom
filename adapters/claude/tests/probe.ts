import { afterEach, beforeEach, expect, test } from "bun:test";
import { chmod, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { UsageProbe } from "../source/limits/probe.ts";

const fakeClaude = `#!/bin/sh
printf 'pid %s\\n' "$$" >> "$PROBE_RECORD"
printf 'started %s\\n' "$*" >> "$PROBE_RECORD"
printf 'entrypoint %s\\n' "\${CLAUDE_CODE_ENTRYPOINT:-none}" >> "$PROBE_RECORD"
while IFS= read -r line; do
  identifier=\${line#*\\"request_id\\":\\"}
  identifier=\${identifier%%\\"*}
  case "$line" in
    *'"subtype":"initialize"'*)
      printf '{"type":"control_response","response":{"subtype":"success","request_id":"%s","response":{"commands":[]}}}\\n' "$identifier" ;;
    *'"subtype":"get_usage","skip_behaviors":true'*)
      printf 'asked %s\\n' "$identifier" >> "$PROBE_RECORD"
      case "$PROBE_ANSWER" in
        unavailable)
          printf '{"type":"control_response","response":{"subtype":"success","request_id":"%s","response":{"subscription_type":null,"rate_limits_available":false}}}\\n' "$identifier" ;;
        refused)
          printf '{"type":"control_response","response":{"subtype":"error","request_id":"%s","error":"unknown request"}}\\n' "$identifier" ;;
        silent) ;;
        *)
          printf '{"type":"system","subtype":"status"}\\n'
          printf '{"type":"control_response","response":{"subtype":"success","request_id":"%s","response":{"subscription_type":"max","rate_limits_available":true,"rate_limits":{"five_hour":{"utilization":62,"resets_at":"2026-12-02T15:00:00Z"},"seven_day":{"utilization":31.5,"resets_at":"2026-12-07T09:00:00.000Z"},"seven_day_opus":null,"seven_day_sonnet":{"utilization":80,"resets_at":"2026-12-07T09:00:00Z"}}}}}\\n' "$identifier" ;;
      esac ;;
  esac
done
`;

let folder: string;
let program: string;
let record: string;

beforeEach(async () => {
  folder = await mkdtemp(join(tmpdir(), "probe-"));
  program = join(folder, "claude");
  record = join(folder, "record");
  await writeFile(program, fakeClaude);
  await chmod(program, 0o755);
  await writeFile(record, "");
});

afterEach(async () => {
  await rm(folder, { recursive: true, force: true });
});

function probe(answer: string, patienceInMilliseconds = 5_000, idleInMilliseconds = 60_000) {
  return new UsageProbe({
    program,
    environment: {
      PATH: "/usr/bin:/bin",
      PROBE_RECORD: record,
      PROBE_ANSWER: answer,
      CLAUDE_CODE_ENTRYPOINT: "cli",
      CLAUDECODE: "1",
    },
    patienceInMilliseconds,
    idleInMilliseconds,
  });
}

async function recorded(): Promise<string[]> {
  return (await readFile(record, "utf8")).split("\n").filter((line) => line !== "");
}

async function hasEnded(): Promise<boolean> {
  const line = (await recorded()).find((each) => each.startsWith("pid "));
  if (line === undefined) {
    return false;
  }
  const identifier = Number(line.slice("pid ".length));
  for (let attempt = 0; attempt < 200; attempt += 1) {
    try {
      process.kill(identifier, 0);
    } catch {
      return true;
    }
    await Bun.sleep(25);
  }
  return false;
}

test("nothing is started until the host asks for the limits", async () => {
  probe("read");
  await Bun.sleep(200);

  expect(await recorded()).toEqual([]);
});

test("one probe without a session, tools or hooks answers every reading", async () => {
  const usage = probe("read");

  const first = await usage.read();
  const second = await usage.read();
  usage.stop();

  expect(first).toEqual({
    status: "read",
    windows: [
      { bucket: "five_hour", usedPercent: 62, windowMinutes: 300, resetsAt: 1796223600 },
      { bucket: "seven_day", usedPercent: 31.5, windowMinutes: 10080, resetsAt: 1796634000 },
    ],
  });
  expect(second).toEqual(first);
  const lines = await recorded();
  expect(lines.slice(1, 5)).toEqual([
    'started --print --verbose --input-format stream-json --output-format stream-json --no-session-persistence --tools  --strict-mcp-config --settings {"disableAllHooks":true}',
    "entrypoint none",
    "asked blossom-2",
    "asked blossom-3",
  ]);
});

test("a plan without limits is unavailable and a refused request fails", async () => {
  const unavailable = probe("unavailable");
  expect(await unavailable.read()).toEqual({ status: "unavailable" });
  unavailable.stop();

  const refused = probe("refused");
  expect(await refused.read()).toEqual({ status: "failed" });
  refused.stop();
});

test("a probe that does not answer in time fails and is ended", async () => {
  const silent = probe("silent", 1_000);

  expect(await silent.read()).toEqual({ status: "failed" });
  expect(await hasEnded()).toBe(true);
});

test("a probe left without readings ends by itself", async () => {
  const idle = probe("read", 5_000, 100);

  expect((await idle.read()).status).toBe("read");
  expect(await hasEnded()).toBe(true);
});

test("a command line that cannot be started fails", async () => {
  const missing = new UsageProbe({
    program: join(folder, "missing"),
    environment: { PATH: "/usr/bin:/bin" },
    patienceInMilliseconds: 5_000,
    idleInMilliseconds: 60_000,
  });

  expect(await missing.read()).toEqual({ status: "failed" });
});
