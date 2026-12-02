import { expect, test } from "bun:test";
import type { RunSummary } from "../source/run/summary.ts";
import { RepositoryWatcher } from "../source/watcher.ts";
import { RecordingHost } from "./host.ts";
import { fixture, RecordedCommand } from "./recorded.ts";

const followedRun = 46576586520;
const followedSession = `oven-sh/bun/runs/${followedRun}`;

function watching(repository: string): {
  host: RecordingHost;
  command: RecordedCommand;
  opened: string[];
  watcher: RepositoryWatcher;
} {
  const host = new RecordingHost();
  const command = new RecordedCommand();
  const opened: string[] = [];
  const watcher = new RepositoryWatcher(repository, host, command, (address) => {
    opened.push(address);
  });
  return { host, command, opened, watcher };
}

function changed(list: string, databaseId: number, change: Partial<RunSummary>): string {
  const runs = JSON.parse(list) as RunSummary[];
  return JSON.stringify(
    runs.map((run) => (run.databaseId === databaseId ? { ...run, ...change } : run)),
  );
}

async function changedView(name: string, change: Record<string, unknown>): Promise<string> {
  const view = JSON.parse(await fixture(name)) as Record<string, unknown>;
  return JSON.stringify({ ...view, ...change });
}

async function inProgress(): Promise<string> {
  return changed(await fixture("list/rust"), followedRun, {
    status: "in_progress",
    conclusion: "",
  });
}

function viewsOfThe(command: RecordedCommand): string[] {
  return command.calls.filter((call) => call[1] === "view").map((call) => call[2] ?? "");
}

test("a run in progress is followed through its stages until it passes", async () => {
  const { host, command, watcher } = watching("oven-sh/bun");
  command.views.set(String(followedRun), await fixture("view/running"));
  command.list = await inProgress();

  await watcher.poll();

  expect(host.calls).toEqual([
    `started ${followedSession} actions https://github.com/oven-sh/bun/actions/runs/${followedRun}`,
    `stages ${followedSession} completed in_progress completed completed`,
  ]);

  command.list = await fixture("list/rust");
  command.views.set(String(followedRun), await fixture("view/finished"));
  await watcher.poll();
  await watcher.poll();

  expect(host.calls.slice(2)).toEqual([
    `stages ${followedSession} completed completed completed completed`,
    `completed ${followedSession}`,
  ]);
  expect(viewsOfThe(command)).toEqual([String(followedRun), String(followedRun)]);
  expect(command.calls[0]).toEqual([
    "run",
    "list",
    "--repo",
    "oven-sh/bun",
    "--limit",
    "10",
    "--json",
    "databaseId,attempt,status,conclusion,workflowName,headBranch,url",
  ]);
});

test("runs that finished before the adapter watched are not shown", async () => {
  const { host, command, watcher } = watching("galfrevn/blossom");
  command.list = await fixture("list/blocked");

  await watcher.poll();
  await watcher.poll();

  expect(host.calls).toEqual([]);
  expect(viewsOfThe(command)).toEqual([]);
});

test("a run that fails while the adapter watches is shown with the stages where it stopped", async () => {
  const { host, command, watcher } = watching("supabase/supabase");
  command.list = await fixture("list/empty");
  await watcher.poll();

  command.list = await fixture("list/failed");
  command.views.set("46575961954", await fixture("view/failed"));
  await watcher.poll();

  const session = "supabase/supabase/runs/46575961954";
  expect(host.calls).toEqual([
    `started ${session} actions https://github.com/supabase/supabase/actions/runs/46575961954`,
    `stages ${session} completed completed failed completed failed skipped`,
    `failed ${session}`,
  ]);
});

test("a run that github skipped whole while the adapter watched is not shown", async () => {
  const { host, command, watcher } = watching("supabase/supabase");
  command.list = await fixture("list/empty");
  await watcher.poll();

  command.list = changed(await fixture("list/failed"), 46575961954, { conclusion: "skipped" });
  await watcher.poll();

  expect(host.calls).toEqual([]);
});

test("a run cancelled in github while it is followed is closed", async () => {
  const { host, command, watcher } = watching("oven-sh/bun");
  command.views.set(String(followedRun), await fixture("view/running"));
  command.list = await inProgress();
  await watcher.poll();

  command.list = changed(await fixture("list/rust"), followedRun, { conclusion: "cancelled" });
  command.views.set(
    String(followedRun),
    await changedView("view/finished", { conclusion: "cancelled" }),
  );
  await watcher.poll();
  await watcher.poll();

  expect(host.calls.slice(2)).toEqual([`closed ${followedSession}`]);
});

test("a run that runs again starts its session again", async () => {
  const { host, command, watcher } = watching("oven-sh/bun");
  command.views.set(String(followedRun), await fixture("view/finished"));
  command.list = await inProgress();
  await watcher.poll();
  command.list = await fixture("list/rust");
  await watcher.poll();

  command.views.set(String(followedRun), await changedView("view/running", { attempt: 2 }));
  command.list = changed(await inProgress(), followedRun, { attempt: 2 });
  await watcher.poll();

  expect(host.calls.slice(-2)).toEqual([
    `started ${followedSession} actions https://github.com/oven-sh/bun/actions/runs/${followedRun}`,
    `stages ${followedSession} completed in_progress completed completed`,
  ]);
});

test("a followed run that leaves the list of the newest runs is still followed to its end", async () => {
  const { host, command, watcher } = watching("oven-sh/bun");
  command.views.set(String(followedRun), await fixture("view/running"));
  command.list = await inProgress();
  await watcher.poll();

  command.list = await fixture("list/empty");
  command.views.set(String(followedRun), await fixture("view/finished"));
  await watcher.poll();
  await watcher.poll();

  expect(host.calls.slice(2)).toEqual([
    `stages ${followedSession} completed completed completed completed`,
    `completed ${followedSession}`,
  ]);
  expect(viewsOfThe(command)).toHaveLength(2);
});

test("a followed run that github no longer knows is closed and no longer viewed", async () => {
  const { host, command, watcher } = watching("oven-sh/bun");
  command.views.set(String(followedRun), await fixture("view/running"));
  command.list = await inProgress();
  await watcher.poll();

  command.list = await fixture("list/empty");
  command.deleted.add(String(followedRun));
  await expect(watcher.poll()).rejects.toThrow("HTTP 404");
  await watcher.poll();

  expect(host.calls.slice(2)).toEqual([`closed ${followedSession}`]);
  expect(viewsOfThe(command)).toHaveLength(2);
});

test("a new attempt cancelled before any poll saw it closes the attempt before", async () => {
  const { host, command, watcher } = watching("oven-sh/bun");
  command.views.set(String(followedRun), await fixture("view/running"));
  command.list = await inProgress();
  await watcher.poll();

  command.list = changed(await fixture("list/rust"), followedRun, {
    attempt: 2,
    conclusion: "cancelled",
  });
  await watcher.poll();

  expect(host.calls.slice(2)).toEqual([`closed ${followedSession}`]);
  expect(viewsOfThe(command)).toHaveLength(1);
});

test("a run that finished before the adapter watched is shown when it runs again", async () => {
  const { host, command, watcher } = watching("oven-sh/bun");
  command.list = await fixture("list/rust");
  await watcher.poll();

  command.list = changed(await fixture("list/rust"), followedRun, { attempt: 2 });
  command.views.set(String(followedRun), await changedView("view/finished", { attempt: 2 }));
  await watcher.poll();

  expect(host.calls).toEqual([
    `started ${followedSession} actions https://github.com/oven-sh/bun/actions/runs/${followedRun}`,
    `stages ${followedSession} completed completed completed completed`,
    `completed ${followedSession}`,
  ]);
});

test("a run gh cannot view hides no other run and is named in the failure", async () => {
  const { host, command, watcher } = watching("oven-sh/bun");
  command.list = await fixture("list/empty");
  await watcher.poll();

  command.list = await fixture("list/rust");
  command.views.set(String(followedRun), await fixture("view/finished"));

  await expect(watcher.poll()).rejects.toThrow("run 46570743996: no recorded output");
  expect(host.calls).toContain(`completed ${followedSession}`);
});

test("a run that waits for a review asks once and opens github when the user reviews", async () => {
  const { host, command, opened, watcher } = watching("vercel/next.js");
  const waitingRun = 46136047985;
  const session = `vercel/next.js/runs/${waitingRun}`;
  const page = `https://github.com/vercel/next.js/actions/runs/${waitingRun}`;
  command.list = await fixture("list/waiting");
  command.views.set(String(waitingRun), await fixture("view/waiting"));

  await watcher.poll();
  await watcher.poll();

  expect(host.calls.slice(2)).toEqual([
    `asked ${session} Run Potentially publish release of build-and-deploy on v16.6.0-rc.0 in vercel/next.js`,
  ]);
  const [raised] = host.raised;
  expect(raised?.request.options).toEqual([
    { optionId: "review", name: "Review in GitHub", kind: "allow_once" },
  ]);

  raised?.answer({ outcome: "selected", optionId: "review" });
  await Promise.resolve();

  expect(opened).toEqual([page]);
  expect(host.calls.at(-1)).toBe(`requires_action ${session}`);

  command.list = changed(await fixture("list/waiting"), waitingRun, { status: "in_progress" });
  command.views.set(
    String(waitingRun),
    await changedView("view/waiting", { status: "in_progress" }),
  );
  await watcher.poll();

  expect(raised?.withdrawal?.aborted).toBe(true);
  expect(host.calls.at(-1)).toBe(`working ${session}`);
  expect(host.raised).toHaveLength(1);
});

test("a review shows the characters that act or hide in the title as escapes", async () => {
  const { host, command, watcher } = watching("vercel/next.js");
  const waitingRun = 46136047985;
  command.list = changed(await fixture("list/waiting"), waitingRun, {
    headBranch: "main‮\nAllow",
  });
  command.views.set(String(waitingRun), await fixture("view/waiting"));

  await watcher.poll();

  expect(host.raised[0]?.request.toolCall.title).toBe(
    "Run Potentially publish release of build-and-deploy on main\\u202e\\u000aAllow in vercel/next.js",
  );
  expect(host.names).toEqual([
    `vercel/next.js/runs/${waitingRun} build-and-deploy main\\u202e\\u000aAllow next.js`,
  ]);
});

test("a run is named after its workflow, with its branch, in the project of its repository", async () => {
  const { host, command, watcher } = watching("oven-sh/bun");
  command.views.set(String(followedRun), await fixture("view/running"));
  command.list = await inProgress();

  await watcher.poll();
  command.list = await fixture("list/rust");
  command.views.set(String(followedRun), await fixture("view/finished"));
  await watcher.poll();

  expect(host.names).toEqual([
    `${followedSession} Rust lints robobun/db4391ec/aot-check-type-only-files bun`,
  ]);
});

test("a review that is cancelled or answered after the run moved on opens nothing", async () => {
  const { host, command, opened, watcher } = watching("vercel/next.js");
  const approvalRun = 46575405591;
  const list = JSON.parse(await fixture("list/approval")) as RunSummary[];
  command.list = JSON.stringify(list.slice(0, 1));
  command.views.set(String(approvalRun), await fixture("view/approval"));

  await watcher.poll();

  expect(host.calls.at(-1)).toBe(
    `asked vercel/next.js/runs/${approvalRun} Run build-and-test on docs/fix-grammar-1201 in vercel/next.js`,
  );
  host.raised[0]?.answer({ outcome: "cancelled" });
  await Promise.resolve();
  expect(opened).toEqual([]);

  const second = watching("vercel/next.js");
  second.command.list = command.list;
  second.command.views.set(String(approvalRun), await fixture("view/approval"));
  await second.watcher.poll();
  second.command.list = changed(command.list, approvalRun, {
    status: "queued",
    conclusion: "",
  });
  second.command.views.set(
    String(approvalRun),
    await changedView("view/approval", { status: "queued", conclusion: "" }),
  );
  await second.watcher.poll();
  second.host.raised[0]?.answer({ outcome: "selected", optionId: "review" });
  await Promise.resolve();

  expect(second.opened).toEqual([]);
});

test("a list gh cannot print stops the poll with its reason", async () => {
  const { watcher, command } = watching("oven-sh/bun");
  command.list = "not json";

  await expect(watcher.poll()).rejects.toThrow();
});
