import { expect, test } from "bun:test";
import { SessionTracker } from "../source/session/tracker.ts";
import { eventOf, hookBody } from "./body.ts";
import { RecordingHost } from "./host.ts";

function scene(): { host: RecordingHost; tracker: SessionTracker } {
  const host = new RecordingHost();
  return { host, tracker: new SessionTracker(host, "vibe", () => true) };
}

function prompt(sessionIdentifier: string, parent?: string): object {
  return hookBody(sessionIdentifier, "pre_agent", {
    parent_session_id: parent ?? null,
    agent_name: parent === undefined ? "main" : "reviewer",
    turn_id: "turn-1",
    prompt: "Fix the flaky notch tests\nwith the whole log pasted below",
  });
}

function tool(
  sessionIdentifier: string,
  eventName: string,
  call: string,
  toolName: string,
  fields: Record<string, unknown> = {},
): object {
  return hookBody(sessionIdentifier, eventName, {
    tool_name: toolName,
    tool_call_id: call,
    tool_input: {},
    ...fields,
  });
}

function notification(sessionIdentifier: string, notificationType: string, parent?: string) {
  return hookBody(sessionIdentifier, "notification", {
    parent_session_id: parent ?? null,
    notification_type: notificationType,
    message: "Vibe needs your approval",
    agent_name: "main",
  });
}

function inside(child: string, eventName: string, parent = "first"): object {
  return hookBody(child, eventName, { parent_session_id: parent, agent_name: "reviewer" });
}

test("a prompt starts the session, named after its first line and its folder, working", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));

  expect(host.calls).toEqual(["started first vibe"]);
  expect(host.work).toEqual(["first titled Fix the flaky notch tests of blossom"]);
});

test("a turn goes from working to done, with its tool as the activity and a step", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(
    eventOf(
      tool("first", "pre_tool", "call-1", "file_system.edit", {
        tool_input: { file_path: "/a/notch.rs" },
      }),
    ),
  );
  tracker.observe(
    eventOf(tool("first", "post_tool", "call-1", "file_system.edit", { tool_status: "success" })),
  );
  tracker.observe(eventOf(hookBody("first", "post_agent", { agent_name: "main" })));
  tracker.observe(eventOf(notification("first", "turn_completed")));

  expect(host.calls).toEqual(["started first vibe", "completed first"]);
  expect(host.work.slice(1)).toEqual([
    "first plans Edit notch.rs:in_progress",
    'first does "Edit notch.rs"',
    "first plans Edit notch.rs:completed",
    'first does ""',
  ]);
});

test("a tool that failed is a failed step, and a turn that failed is failed", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "pre_tool", "call-1", "file_system.bash")));
  tracker.observe(eventOf(tool("first", "pre_tool", "call-2", "file_system.read_file")));
  tracker.observe(
    eventOf(tool("first", "post_tool", "call-1", "file_system.bash", { tool_status: "failure" })),
  );
  tracker.observe(eventOf(notification("first", "turn_failed")));

  expect(host.calls).toEqual(["started first vibe", "failed first"]);
  expect(host.work.filter((line) => line.includes("plans")).at(-1)).toBe(
    "first plans Running a command:failed Reading a file:failed",
  );
});

test("an approval or a question needs the user until the agent works again, and is never answered", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "pre_tool", "call-1", "file_system.bash")));
  tracker.observe(eventOf(notification("first", "approval_requested")));
  tracker.observe(eventOf(hookBody("first", "pre_llm", { agent_name: "main", model: "devstral" })));
  tracker.observe(eventOf(notification("first", "question_asked")));
  tracker.observe(
    eventOf(tool("first", "post_tool", "call-2", "ask_user_question", { tool_status: "success" })),
  );

  expect(host.calls).toEqual([
    "started first vibe",
    "requires_action first",
    "working first",
    "requires_action first",
    "working first",
  ]);
});

test("a subagent is counted from its prompt to the end of its turn, and its events are not steps", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "pre_tool", "call-1", "agents.spawn")));
  tracker.observe(eventOf(prompt("child", "first")));
  tracker.observe(eventOf(inside("child", "pre_tool")));
  tracker.observe(eventOf(notification("child", "turn_completed", "first")));
  tracker.observe(eventOf(inside("child", "post_agent")));
  tracker.observe(
    eventOf(tool("first", "post_tool", "call-1", "agents.spawn", { tool_status: "success" })),
  );

  expect(host.calls).toEqual(["started first vibe"]);
  expect(host.work.filter((line) => line.includes("runs"))).toEqual([
    "first runs 1",
    "first runs 0",
  ]);
  expect(host.work.filter((line) => line.includes("plans")).at(-1)).toBe(
    "first plans Running a subagent:completed",
  );
});

test("an approval a subagent waits for makes its parent need the user", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(prompt("child", "first")));
  tracker.observe(eventOf(notification("child", "approval_requested", "first")));
  tracker.observe(eventOf(inside("child", "pre_llm")));

  expect(host.calls).toEqual(["started first vibe", "requires_action first", "working first"]);
});

test("the end of the turn sets the subagents to none, and ignores what they send after", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(prompt("child", "first")));
  tracker.observe(eventOf(notification("first", "turn_completed")));
  tracker.observe(eventOf(inside("child", "post_agent")));
  tracker.observe(eventOf(notification("child", "approval_requested", "first")));

  expect(host.calls).toEqual(["started first vibe", "completed first"]);
  expect(host.work.filter((line) => line.includes("runs"))).toEqual([
    "first runs 1",
    "first runs 0",
  ]);
});

test("the next prompt starts a new turn with no steps of the last one", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(tool("first", "pre_tool", "call-1", "file_system.bash")));
  tracker.observe(
    eventOf(tool("first", "post_tool", "call-1", "file_system.bash", { tool_status: "success" })),
  );
  tracker.observe(eventOf(notification("first", "turn_completed")));
  tracker.observe(eventOf(prompt("first")));

  expect(host.calls).toEqual(["started first vibe", "completed first", "working first"]);
  expect(host.work.at(-1)).toBe("first plans");
});

test("a tool that ends after the turn does not make it work again", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(prompt("first")));
  tracker.observe(eventOf(notification("first", "turn_completed")));
  tracker.observe(eventOf(tool("first", "post_tool", "call-1", "file_system.bash")));
  tracker.observe(eventOf(notification("first", "approval_requested")));

  expect(host.calls).toEqual(["started first vibe", "completed first"]);
});

test("events of a session it never saw start nothing, and its end closes it once", () => {
  const { host, tracker } = scene();

  tracker.observe(eventOf(tool("first", "pre_tool", "call-1", "file_system.bash")));
  tracker.observe(eventOf(notification("first", "turn_completed")));
  tracker.observe(eventOf(prompt("child", "first")));
  tracker.observe(eventOf(prompt("second")));
  tracker.observe(eventOf(hookBody("second", "session_end", { reason: "exit" })));
  tracker.observe(eventOf(hookBody("second", "session_end", { reason: "exit" })));

  expect(host.calls).toEqual(["started second vibe", "closed second"]);
});

test("a prompt places the session in the terminal its hook found, once for each terminal", () => {
  const { host, tracker } = scene();
  const terminal = { program: "Apple_Terminal", device: "/dev/ttys004" };

  tracker.observe(eventOf(prompt("first"), 4821, terminal));
  tracker.observe(eventOf(prompt("first"), 4821, terminal));
  tracker.observe(eventOf(prompt("first"), 4821, { ...terminal, device: "/dev/ttys005" }));
  tracker.observe(eventOf(prompt("child", "first"), 4821, terminal));

  expect(host.places).toEqual([
    "first in Apple_Terminal /dev/ttys004",
    "first in Apple_Terminal /dev/ttys005",
  ]);
});

test("sixty-four sessions at most, closing the one heard from least recently", () => {
  const { host, tracker } = scene();

  for (let index = 0; index < 65; index += 1) {
    tracker.observe(eventOf(prompt(`session-${index}`)));
    tracker.observe(eventOf(tool("session-0", "pre_tool", `call-${index}`, "file_system.bash")));
  }

  expect(host.calls).toContain("closed session-1");
  expect(host.calls).not.toContain("closed session-0");
});
