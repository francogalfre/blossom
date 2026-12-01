import { afterAll, expect, test } from "bun:test";
import { chmodSync, mkdirSync, mkdtempSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { readRegistration, registrationPathOf } from "../source/service/registration.ts";

const root = mkdtempSync("/tmp/blossom");
let nextFile = 1;

afterAll(() => {
  rmSync(root, { recursive: true });
});

function registered(content: string): string {
  const path = join(root, `service-${nextFile}.json`);
  nextFile += 1;
  writeFileSync(path, content, { mode: 0o600 });
  return path;
}

function registration(changes: object): string {
  return registered(
    JSON.stringify({
      url: "http://127.0.0.1:4096",
      pid: process.pid,
      version: "2.4.3",
      password: "secret",
      ...changes,
    }),
  );
}

test("the file is in the state folder, or in the one of XDG when it is set and not empty", () => {
  expect(registrationPathOf({})).toBe(
    join(homedir(), ".local", "state", "opencode", "service.json"),
  );
  expect(registrationPathOf({ XDG_STATE_HOME: "" })).toBe(
    join(homedir(), ".local", "state", "opencode", "service.json"),
  );
  expect(registrationPathOf({ XDG_STATE_HOME: "/state" })).toBe("/state/opencode/service.json");
});

test("a registration on the loopback gives its address and the password as basic authentication", () => {
  const endpoint = readRegistration(registration({}));

  expect(endpoint?.url.href).toBe("http://127.0.0.1:4096/");
  expect(endpoint?.authorization).toBe(`Basic ${btoa("opencode:secret")}`);
  for (const url of ["http://localhost:4096", "http://[::1]:4096/"]) {
    expect(readRegistration(registration({ url }))).toBeDefined();
  }
  expect(readRegistration(registration({ password: undefined }))?.authorization).toBeUndefined();
});

test("an address off the loopback, or one that carries more than a host and a port, is refused", () => {
  const urls = [
    "https://127.0.0.1:4096",
    "http://0.0.0.0:4096",
    "http://192.168.1.2:4096",
    "http://example.com:4096",
    "http://127.0.0.1.example.com:4096",
    "http://user:pass@127.0.0.1:4096",
    "http://127.0.0.1:4096/api",
    "http://127.0.0.1:4096/?next=elsewhere",
    "ws://127.0.0.1:4096",
    "file:///etc/passwd",
    "not an address",
  ];

  for (const url of urls) {
    expect(readRegistration(registration({ url }))).toBeUndefined();
  }
});

test("a file that is missing, not json, too large, a link or of the wrong shape is no registration", () => {
  const target = registration({});
  const link = join(root, "link.json");
  symlinkSync(target, link);
  const folder = join(root, "folder.json");
  mkdirSync(folder);

  const paths = [
    join(root, "missing.json"),
    registered("not json"),
    registered(""),
    registered("[]"),
    registered(`{"url":"http://127.0.0.1:4096","padding":"${"x".repeat(70_000)}"}`),
    registration({ url: 4096 }),
    registration({ password: 4096 }),
    link,
    folder,
  ];

  for (const path of paths) {
    expect(readRegistration(path)).toBeUndefined();
  }
});

test("a registration whose process is gone, or is not a process of the user, is refused", () => {
  const exited = Bun.spawnSync(["/usr/bin/true"]).pid;

  for (const pid of [exited, 1, 0, -4, 4.5, "4821", undefined]) {
    expect(readRegistration(registration({ pid }))).toBeUndefined();
  }
});

test("a file others can read or write, or a named pipe, is no registration and does not block", () => {
  const shared = registration({});
  chmodSync(shared, 0o644);
  const pipe = join(root, "pipe.json");
  Bun.spawnSync(["/usr/bin/mkfifo", pipe]);

  expect(readRegistration(shared)).toBeUndefined();
  expect(readRegistration(pipe)).toBeUndefined();
});
