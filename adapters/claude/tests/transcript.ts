import { afterAll, afterEach, beforeEach, expect, spyOn, test } from "bun:test";
import { execFileSync } from "node:child_process";
import {
  appendFileSync,
  linkSync,
  mkdirSync,
  mkdtempSync,
  realpathSync,
  rmSync,
  symlinkSync,
  truncateSync,
  writeFileSync,
} from "node:fs";
import { tmpdir, userInfo } from "node:os";
import { join } from "node:path";
import { withinTime } from "../source/transcript/deadline.ts";
import { endOfTheMarkOfAnInterruption } from "../source/transcript/interruption.ts";
import { TranscriptReader } from "../source/transcript/reader.ts";

const session = "b3f089eb-a9e4-42b1-b3da-b0a733d1b42c";
const largestEndInBytes = 4_096;
const home = realpathSync(mkdtempSync(join(tmpdir(), "transcript-")));
const projects = join(home, "projects");
const project = join(projects, "-Users-someone-blossom");
const transcript = join(project, `${session}.jsonl`);
const elsewhere = join(home, "elsewhere");

const prompt = line({ type: "user", message: { role: "user", content: "count to ten" } });
const answer = line({
  type: "assistant",
  message: { role: "assistant", content: [{ type: "text", text: "1 2 3" }] },
});
const interruption = line({
  type: "user",
  message: { role: "user", content: [{ type: "text", text: "[Request interrupted by user]" }] },
  isSidechain: false,
});
const interruptionOfATool = line({
  type: "user",
  message: {
    role: "user",
    content: [{ type: "text", text: "[Request interrupted by user for tool use]" }],
  },
});
const bookkeeping = [
  line({ type: "last-prompt", lastPrompt: "count to ten" }),
  line({ type: "mode", mode: "default" }),
  line({ type: "system", subtype: "turn_duration", durationMs: 6000 }),
].join("");

function line(entry: object): string {
  return `${JSON.stringify(entry)}\n`;
}

function reader(userIdentifier = userInfo().uid): TranscriptReader {
  return new TranscriptReader({
    projectsFolder: projects,
    userIdentifier,
    largestEndInBytes,
    longestLookInMilliseconds: 1_000,
  });
}

beforeEach(() => {
  rmSync(home, { recursive: true, force: true });
  mkdirSync(project, { recursive: true });
  mkdirSync(elsewhere, { recursive: true });
});

afterAll(() => {
  rmSync(home, { recursive: true, force: true });
});

let consoleSpies: ReturnType<typeof spyOn>[] = [];

beforeEach(() => {
  consoleSpies = [
    spyOn(console, "log"),
    spyOn(console, "error"),
    spyOn(console, "warn"),
    spyOn(console, "info"),
    spyOn(console, "debug"),
  ];
});

afterEach(() => {
  for (const spy of consoleSpies) {
    expect(spy).not.toHaveBeenCalled();
    spy.mockRestore();
  }
});

function markEnd(end: string, startsInsideALine = false): number | undefined {
  return endOfTheMarkOfAnInterruption(end, startsInsideALine);
}

function bytesOf(text: string): number {
  return Buffer.byteLength(text);
}

test("the mark of an interruption is the last message of the session", () => {
  expect(markEnd(prompt + answer + interruption)).toBe((prompt + answer + interruption).length);
  expect(markEnd(prompt + interruptionOfATool)).toBe((prompt + interruptionOfATool).length);
  expect(markEnd(prompt + answer + interruption + bookkeeping)).toBe(
    (prompt + answer + interruption).length,
  );
});

test("a message after the mark, or none, is not an interruption", () => {
  expect(markEnd(prompt + answer)).toBeUndefined();
  expect(markEnd(interruption + prompt)).toBeUndefined();
  expect(markEnd(interruption + answer + bookkeeping)).toBeUndefined();
  expect(markEnd("")).toBeUndefined();
  expect(markEnd(bookkeeping)).toBeUndefined();
});

test("a prompt that reads like the mark is not one", () => {
  const typed = line({
    type: "user",
    message: { role: "user", content: "[Request interrupted by user]" },
  });
  const withMore = line({
    type: "user",
    message: {
      role: "user",
      content: [
        { type: "text", text: "[Request interrupted by user]" },
        { type: "text", text: "and more" },
      ],
    },
  });
  const ofASubagent = line({
    type: "user",
    isSidechain: true,
    message: { role: "user", content: [{ type: "text", text: "[Request interrupted by user]" }] },
  });
  expect(markEnd(answer + typed)).toBeUndefined();
  expect(markEnd(answer + withMore)).toBeUndefined();
  expect(markEnd(answer + ofASubagent)).toBeUndefined();
});

test("only whole lines that read count", () => {
  expect(markEnd(answer + interruption.slice(0, -1))).toBeUndefined();
  expect(markEnd(interruption.slice(10), true)).toBeUndefined();
  expect(markEnd(interruption.slice(10) + bookkeeping, true)).toBeUndefined();
  expect(markEnd(interruption + "{not json\n" + bookkeeping)).toBeUndefined();
});

test("the transcript of the session says where the last mark ends, and nothing else", async () => {
  const accented = line({
    type: "assistant",
    message: { role: "assistant", content: [{ type: "text", text: "año ñandú 🌸" }] },
  });
  writeFileSync(transcript, prompt + accented + interruption + bookkeeping);
  const end = await reader().look(session, transcript, undefined);

  expect(end).toEqual({
    size: bytesOf(prompt + accented + interruption + bookkeeping),
    endOfTheLastInterruption: bytesOf(prompt + accented + interruption),
  });
  expect(Object.keys(end ?? {}).toSorted()).toEqual(["endOfTheLastInterruption", "size"]);

  writeFileSync(transcript, prompt + answer);
  expect(await reader().look(session, transcript, undefined)).toEqual({
    size: bytesOf(prompt + answer),
    endOfTheLastInterruption: undefined,
  });
});

test("a file that did not change since the last look is not read again", async () => {
  writeFileSync(transcript, prompt + interruption);
  const size = bytesOf(prompt + interruption);

  expect(await reader().look(session, transcript, size)).toEqual({
    size,
    endOfTheLastInterruption: undefined,
  });
  expect(await reader().look(session, transcript, size - 1)).toEqual({
    size,
    endOfTheLastInterruption: size,
  });
});

test("the folder of projects may be a link the user made", async () => {
  writeFileSync(transcript, prompt + interruption);
  const linkedHome = join(elsewhere, "home");
  symlinkSync(projects, linkedHome);
  const throughTheLink = new TranscriptReader({
    projectsFolder: linkedHome,
    userIdentifier: userInfo().uid,
    largestEndInBytes,
    longestLookInMilliseconds: 1_000,
  });
  expect(
    await throughTheLink.look(
      session,
      join(linkedHome, "-Users-someone-blossom", `${session}.jsonl`),
      undefined,
    ),
  ).toEqual({
    size: bytesOf(prompt + interruption),
    endOfTheLastInterruption: bytesOf(prompt + interruption),
  });
});

test("nothing is read from a path that is not the transcript of the session", async () => {
  const outside = join(elsewhere, `${session}.jsonl`);
  writeFileSync(outside, interruption);
  writeFileSync(transcript, interruption);
  mkdirSync(join(project, "subagents"));
  writeFileSync(join(project, "subagents", `${session}.jsonl`), interruption);
  writeFileSync(join(projects, `${session}.jsonl`), interruption);
  writeFileSync(join(project, "other.jsonl"), interruption);
  writeFileSync(join(project, `${session}.json`), interruption);

  const paths = [
    outside,
    join(project, "..", "..", "elsewhere", `${session}.jsonl`),
    `${project}/./${session}.jsonl`,
    `${project}//${session}.jsonl`,
    join(project, "subagents", `${session}.jsonl`),
    join(projects, `${session}.jsonl`),
    join(project, "other.jsonl"),
    join(project, `${session}.json`),
    `${session}.jsonl`,
    `-Users-someone-blossom/${session}.jsonl`,
    `${transcript}\0`,
  ];
  for (const path of paths) {
    expect(await reader().look(session, path, undefined)).toBeUndefined();
  }
  expect(await reader().look("another", transcript, undefined)).toBeUndefined();
  expect(await reader().look("../elsewhere/x", transcript, undefined)).toBeUndefined();
  expect(await reader().look(`${session}/`, `${transcript}/`, undefined)).toBeUndefined();
});

test("a symbolic link is never followed, as the file or as its folder", async () => {
  const outside = join(elsewhere, "secret.jsonl");
  writeFileSync(outside, prompt + interruption);
  symlinkSync(outside, transcript);
  expect(await reader().look(session, transcript, undefined)).toBeUndefined();

  writeFileSync(join(elsewhere, `${session}.jsonl`), prompt + interruption);
  symlinkSync(elsewhere, join(projects, "linked"));
  expect(
    await reader().look(session, join(projects, "linked", `${session}.jsonl`), undefined),
  ).toBeUndefined();
});

test("a file with another name for it elsewhere is not read", async () => {
  const outside = join(elsewhere, "secret.jsonl");
  writeFileSync(outside, prompt + interruption);
  linkSync(outside, transcript);
  expect(await reader().look(session, transcript, undefined)).toBeUndefined();
});

test("a pipe is not waited on", async () => {
  execFileSync("/usr/bin/mkfifo", [transcript]);
  const started = performance.now();
  expect(await reader().look(session, transcript, undefined)).toBeUndefined();
  expect(performance.now() - started).toBeLessThan(500);
});

test("a folder in the place of the file is not read", async () => {
  mkdirSync(transcript);
  expect(await reader().look(session, transcript, undefined)).toBeUndefined();
});

test("a file of another user is not read", async () => {
  writeFileSync(transcript, prompt + interruption);
  expect(await reader(userInfo().uid + 1).look(session, transcript, undefined)).toBeUndefined();
});

test("a file that does not exist gives nothing", async () => {
  expect(await reader().look(session, transcript, undefined)).toBeUndefined();
  rmSync(project, { recursive: true });
  expect(await reader().look(session, transcript, undefined)).toBeUndefined();
});

test("only the end of a large file is read", async () => {
  writeFileSync(transcript, "");
  truncateSync(transcript, 2 ** 30);
  appendFileSync(transcript, `\n${answer}${interruption}`);
  expect(await reader().look(session, transcript, undefined)).toEqual({
    size: 2 ** 30 + 1 + bytesOf(answer + interruption),
    endOfTheLastInterruption: 2 ** 30 + 1 + bytesOf(answer + interruption),
  });

  const fartherThanTheEnd = line({ type: "progress", padding: "x".repeat(largestEndInBytes) });
  writeFileSync(transcript, answer + interruption + fartherThanTheEnd);
  expect(
    (await reader().look(session, transcript, undefined))?.endOfTheLastInterruption,
  ).toBeUndefined();
});

test("a look that takes too long gives nothing", async () => {
  const started = performance.now();
  expect(await withinTime(50, () => new Promise<boolean>(() => undefined))).toBeUndefined();
  expect(performance.now() - started).toBeLessThan(1_000);
  expect(await withinTime(1_000, () => Promise.resolve(true))).toBe(true);
});
