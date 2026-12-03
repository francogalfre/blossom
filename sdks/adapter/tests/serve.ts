import { describe, expect, test } from "bun:test";
import { join } from "node:path";
import { serve } from "../source/serve.ts";

const servePath = join(import.meta.dir, "..", "source", "serve.ts");

async function closedWith(stopHandler: string): Promise<{ stderr: string; exitCode: number }> {
  const script = [
    `const { serve } = await import(${JSON.stringify(servePath)});`,
    `await serve({ displayName: "Probe", agents: [] }, () => {}, { stop: ${stopHandler} });`,
  ].join("\n");
  const run = Bun.spawn(["bun", "-e", script], {
    stdin: "pipe",
    stdout: "ignore",
    stderr: "pipe",
  });
  void run.stdin.end();
  const stderr = await new Response(run.stderr).text();
  return { stderr, exitCode: await run.exited };
}

describe("stopping", () => {
  test("waits for the adapter once the host closes its input and then exits", async () => {
    const stopped = await closedWith(
      `() => new Promise((resolve) => setTimeout(() => { console.error("stopped"); resolve(); }, 100))`,
    );

    expect(stopped).toEqual({ stderr: "stopped\n", exitCode: 0 });
  });

  test("cuts a stop that never ends short after a second and still exits", async () => {
    const stopped = await closedWith("() => new Promise(() => {})");

    expect(stopped).toEqual({
      stderr: "probe adapter: stopping took more than 1000 milliseconds and was cut short\n",
      exitCode: 0,
    });
  });

  test("reports a stop that fails and still exits", async () => {
    const stopped = await closedWith(`() => Promise.reject(new Error("busy"))`);

    expect(stopped).toEqual({
      stderr: "probe adapter: stopping failed. Error: busy\n",
      exitCode: 0,
    });
  });
});

test("an adapter that declares cancel with nothing to cancel with does not start", async () => {
  const manifest = {
    displayName: "Probe",
    agents: [
      {
        agentId: "aurora",
        displayName: "Aurora Code",
        colors: { background: "#d97757", foreground: "#ffffff" },
        capabilities: { start: true, cancel: true },
      },
    ],
  };

  await expect(serve(manifest, () => {}, {})).rejects.toThrow(
    "cancel is declared for aurora, and the handlers have neither cancelTurn nor prompt",
  );
});
