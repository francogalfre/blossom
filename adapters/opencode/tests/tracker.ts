import { expect, test } from "bun:test";
import { SessionTracker } from "../source/session/tracker.ts";
import {
  created,
  envelope,
  eventOf,
  execution,
  permissionAsked,
  questionForm,
  toolEnded,
  toolStarted,
} from "./events.ts";
import { RecordingHost } from "./host.ts";
import { RecordingService } from "./service.ts";

function scene(): { host: RecordingHost; service: RecordingService; tracker: SessionTracker } {
  const host = new RecordingHost();
  const service = new RecordingService();
  return { host, service, tracker: new SessionTracker(host, "opencode", service) };
}

async function settled(): Promise<void> {
  await Bun.sleep(0);
  await Bun.sleep(0);
}

test("a session starts with its execution, named and placed after its folder, and its success is done", async () => {
  const { host, tracker } = scene();

  await tracker.observe(created("first"));
  await tracker.observe(execution("first", "started"));
  await tracker.observe(execution("first", "succeeded"));

  expect(host.calls).toEqual(["started first opencode", "completed first"]);
  expect(host.work).toEqual(["first titled blossom"]);
});

test("a session it did not see created is described, and one that cannot be described is left out", async () => {
  const { host, service, tracker } = scene();
  service.lineages.set("first", { parentIdentifier: undefined, directory: "/Users/someone/notch" });

  await tracker.observe(execution("first", "started"));
  await tracker.observe(execution("first", "succeeded"));
  await tracker.observe(execution("unknown", "started"));
  await tracker.observe(execution("unknown", "started"));

  expect(service.described).toEqual(["first", "unknown", "unknown"]);
  expect(host.calls).toEqual(["started first opencode", "completed first"]);
  expect(host.work).toEqual(["first titled notch"]);
});

test("a failed execution fails and ends the steps that ran", async () => {
  const { host, tracker } = scene();

  await tracker.observe(created("first"));
  await tracker.observe(execution("first", "started"));
  await tracker.observe(toolStarted("first", "call", "shell"));
  await tracker.observe(execution("first", "failed"));

  expect(host.calls).toEqual(["started first opencode", "failed first"]);
  expect(host.work.at(-1)).toBe("first plans Running a command:failed");
});

test("an interrupted execution is done, and the next one starts a new turn", async () => {
  const { host, tracker } = scene();

  await tracker.observe(created("first"));
  await tracker.observe(execution("first", "started"));
  await tracker.observe(toolStarted("first", "call", "shell"));
  await tracker.observe(execution("first", "interrupted"));
  await tracker.observe(execution("first", "started"));

  expect(host.calls).toEqual(["started first opencode", "completed first", "working first"]);
  expect(host.work.at(-1)).toBe("first plans");
});

test("tools are steps by their identifier, and the newest running one is the activity", async () => {
  const { host, tracker } = scene();

  await tracker.observe(created("first"));
  await tracker.observe(execution("first", "started"));
  await tracker.observe(toolStarted("first", "one", "read"));
  await tracker.observe(toolStarted("first", "two", "shell"));
  await tracker.observe(toolEnded("first", "two", false));
  await tracker.observe(toolEnded("first", "one"));
  await tracker.observe(toolEnded("first", "unknown"));

  expect(host.work.slice(1)).toEqual([
    "first plans Reading a file:in_progress",
    'first does "Reading a file"',
    "first plans Reading a file:in_progress Running a command:in_progress",
    'first does "Running a command"',
    "first plans Reading a file:in_progress Running a command:failed",
    'first does "Reading a file"',
    "first plans Reading a file:completed Running a command:failed",
    'first does ""',
  ]);
});

test("a subagent is never a session: its executions count in the session that started it", async () => {
  const { host, tracker } = scene();

  await tracker.observe(created("first"));
  await tracker.observe(created("child", "first"));
  await tracker.observe(created("grandchild", "child"));
  await tracker.observe(execution("first", "started"));
  await tracker.observe(execution("child", "started"));
  await tracker.observe(execution("grandchild", "started"));
  await tracker.observe(toolStarted("child", "call", "shell"));
  await tracker.observe(execution("grandchild", "succeeded"));
  await tracker.observe(eventOf(envelope("session.deleted", { sessionID: "child" })));

  expect(host.calls).toEqual(["started first opencode"]);
  expect(host.work.filter((line) => line.includes(" runs ") || line.includes(" plans "))).toEqual([
    "first runs 1",
    "first runs 2",
    "first runs 1",
    "first runs 0",
  ]);
});

test("a permission is asked in Blossom and its answer replied to opencode", async () => {
  const { host, service, tracker } = scene();

  await tracker.observe(created("first"));
  await tracker.observe(created("child", "first"));
  await tracker.observe(permissionAsked("child", "per_1", ["git push origin main"]));
  await tracker.observe(permissionAsked("first", "per_2", ["rm -rf build"]));
  host.permissions[0]?.answer({ outcome: "selected", optionId: "allow" });
  host.permissions[1]?.answer({ outcome: "selected", optionId: "reject" });
  await settled();

  expect(host.calls).toEqual([
    "started first opencode",
    "requested first shell git push origin main",
    "requested first shell rm -rf build",
  ]);
  expect(
    host.permissions.map((raised) => raised.request.options.map((option) => option.kind)),
  ).toEqual([
    ["allow_once", "reject_once"],
    ["allow_once", "reject_once"],
  ]);
  expect(service.replies).toEqual(["child per_1 once", "first per_2 reject"]);
});

test("a reply opencode refuses leaves the session needing you", async () => {
  const { host, service, tracker } = scene();
  service.isReplyAccepted = false;

  await tracker.observe(created("first"));
  await tracker.observe(permissionAsked("first", "per_1"));
  host.permissions[0]?.answer({ outcome: "selected", optionId: "allow" });
  await settled();

  expect(service.replies).toEqual(["first per_1 once"]);
  expect(host.calls.at(-1)).toBe("requires_action first");
});

test("a permission answered in opencode is withdrawn from Blossom and gets no reply", async () => {
  const { host, service, tracker } = scene();

  await tracker.observe(created("first"));
  await tracker.observe(permissionAsked("first", "per_1"));
  await tracker.observe(
    eventOf(
      envelope("permission.replied", { sessionID: "first", requestID: "per_1", reply: "once" }),
    ),
  );
  await settled();

  expect(host.permissions[0]?.withdrawal?.aborted).toBe(true);
  expect(service.replies).toEqual([]);
  expect(host.calls).toEqual([
    "started first opencode",
    "requested first shell git push origin main",
  ]);
});

test("a permission Blossom does not answer leaves the session needing you until opencode replies", async () => {
  const { host, service, tracker } = scene();

  await tracker.observe(created("first"));
  await tracker.observe(execution("first", "started"));
  await tracker.observe(permissionAsked("first", "per_1"));
  host.permissions[0]?.answer({ outcome: "cancelled" });
  await settled();
  await tracker.observe(
    eventOf(
      envelope("permission.replied", { sessionID: "first", requestID: "per_1", reply: "reject" }),
    ),
  );

  expect(service.replies).toEqual([]);
  expect(host.calls.slice(2)).toEqual(["requires_action first", "working first"]);
});

test("a title that hides or reorders text is escaped, and a very long one is cut", async () => {
  const { host, tracker } = scene();

  await tracker.observe(created("first"));
  await tracker.observe(permissionAsked("first", "per_1", ["echo ‮evil\nrm -rf /"]));
  await tracker.observe(permissionAsked("first", "per_2", [`echo ${"🌸".repeat(20_000)}`]));

  expect(host.calls[1]).toBe("requested first shell echo \\u202eevil\\nrm -rf /");
  const longTitle = host.permissions[1]?.request.toolCall.title ?? "";
  expect(longTitle.length).toBeLessThanOrEqual(16 * 1024);
  expect(longTitle.endsWith("🌸…")).toBe(true);
});

test("a question of one choice is asked in Blossom and answered under its key", async () => {
  const { host, service, tracker } = scene();

  await tracker.observe(created("first"));
  await tracker.observe(questionForm("first", "frm_1"));
  host.questions[0]?.answer({ outcome: "selected", optionId: "SQLite" });
  await settled();

  expect(host.calls).toEqual([
    "started first opencode",
    "asked first Which database should I use?",
  ]);
  expect(host.questions[0]?.request.options).toEqual([
    { optionId: "Postgres", name: "Postgres" },
    { optionId: "SQLite", name: "SQLite" },
  ]);
  expect(service.replies).toEqual(['first frm_1 {"q0":"SQLite"}']);
});

test("another form makes the session need you until it is replied or cancelled", async () => {
  const { host, service, tracker } = scene();

  await tracker.observe(created("first"));
  await tracker.observe(execution("first", "started"));
  await tracker.observe(questionForm("first", "frm_1", [{ key: "q0", type: "boolean" }]));
  await tracker.observe(execution("first", "started"));
  await tracker.observe(
    eventOf(envelope("form.replied", { id: "frm_1", sessionID: "first", answer: { q0: true } })),
  );

  expect(host.questions).toEqual([]);
  expect(service.replies).toEqual([]);
  expect(host.calls.slice(1)).toEqual(["requires_action first", "working first"]);
});

test("a form of a session opencode does not describe, such as global, is left to opencode", async () => {
  const { host, service, tracker } = scene();

  await tracker.observe(questionForm("global", "frm_1"));
  await tracker.observe(permissionAsked("global", "per_1"));

  expect(service.described).toEqual(["global", "global"]);
  expect(host.calls).toEqual([]);
});

test("a deleted session closes and its requests are withdrawn, and so are those of a deleted subagent", async () => {
  const { host, tracker } = scene();

  await tracker.observe(created("first"));
  await tracker.observe(created("child", "first"));
  await tracker.observe(permissionAsked("child", "per_1"));
  await tracker.observe(eventOf(envelope("session.deleted", { sessionID: "child" })));
  await tracker.observe(permissionAsked("first", "per_2"));
  await tracker.observe(eventOf(envelope("session.deleted", { sessionID: "first" })));

  expect(host.permissions.map((raised) => raised.withdrawal?.aborted)).toEqual([true, true]);
  expect(host.calls.at(-1)).toBe("closed first");
});

test("forgetting everything closes every session and withdraws every request", async () => {
  const { host, tracker } = scene();

  await tracker.observe(created("first"));
  await tracker.observe(created("second"));
  await tracker.observe(permissionAsked("first", "per_1"));
  await tracker.observe(execution("second", "started"));
  tracker.forgetEverything();

  expect(host.permissions[0]?.withdrawal?.aborted).toBe(true);
  expect(host.calls.slice(-2)).toEqual(["closed first", "closed second"]);
});

test("past sixteen pending requests the session needs you instead, so the host never stops it", async () => {
  const { host, tracker } = scene();

  await tracker.observe(created("first"));
  await tracker.observe(execution("first", "started"));
  for (let index = 0; index < 17; index += 1) {
    await tracker.observe(permissionAsked("first", `per_${index}`));
  }

  expect(host.permissions).toHaveLength(16);
  expect(host.calls.at(-1)).toBe("requires_action first");
});

test("past sixty-four sessions the one heard from least recently closes", async () => {
  const { host, tracker } = scene();

  for (let index = 0; index < 65; index += 1) {
    await tracker.observe(created(`session-${index}`));
    await tracker.observe(execution(`session-${index}`, "started"));
  }

  expect(host.calls.filter((call) => call.startsWith("closed"))).toEqual(["closed session-0"]);
});
