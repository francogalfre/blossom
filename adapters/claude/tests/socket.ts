import { afterEach, expect, test } from "bun:test";
import {
  chmodSync,
  existsSync,
  lstatSync,
  mkdirSync,
  mkdtempSync,
  renameSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { listenForClaudeCodeHooks } from "../source/hook/server.ts";
import { SessionTracker } from "../source/session/tracker.ts";
import { Clock } from "./clock.ts";
import { RecordingHost } from "./host.ts";
import { hook } from "./payload.ts";

const millisecondsAHookIsHeld = 75_000;

class Scene {
  readonly host = new RecordingHost();
  readonly root = mkdtempSync("/tmp/blossom");
  readonly folder = join(this.root, "claude");
  readonly socketPath = join(this.folder, "socket");
  readonly #listeners: (() => void)[] = [];

  async listen(socketPath = this.socketPath): Promise<() => void> {
    const stopListening = await listenForClaudeCodeHooks(
      new SessionTracker(this.host, "claude", () => true, 1_000, new Clock().runAfter),
      socketPath,
      millisecondsAHookIsHeld,
    );
    this.#listeners.push(stopListening);
    return stopListening;
  }

  async post(payload: object): Promise<number> {
    const response = await fetch("http://localhost/", {
      unix: this.socketPath,
      method: "POST",
      body: JSON.stringify(payload),
    });
    await Bun.sleep(0);
    return response.status;
  }

  leaveAStaleSocket(): void {
    const elsewhere = join(this.root, "bound");
    const listener = Bun.listen({ unix: elsewhere, socket: { data() {} } });
    mkdirSync(this.folder);
    renameSync(elsewhere, this.socketPath);
    listener.stop(true);
  }

  close(): void {
    for (const stopListening of this.#listeners) {
      stopListening();
    }
    rmSync(this.root, { recursive: true });
  }
}

const scenes: Scene[] = [];

function openScene(): Scene {
  const scene = new Scene();
  scenes.push(scene);
  return scene;
}

function modeOf(path: string): number {
  return lstatSync(path).mode & 0o777;
}

afterEach(() => {
  for (const scene of scenes.splice(0)) {
    scene.close();
  }
});

test("the folder and the socket are created for the user only", async () => {
  const scene = openScene();
  await scene.listen();

  expect(modeOf(scene.folder)).toBe(0o700);
  expect(lstatSync(scene.socketPath).isSocket()).toBe(true);
  expect(modeOf(scene.socketPath)).toBe(0o600);
});

test("a hook posted to the socket reaches the listener", async () => {
  const scene = openScene();
  await scene.listen();

  expect(await scene.post(hook("first", "UserPromptSubmit"))).toBe(200);
  expect(scene.host.calls).toEqual(["started first claude"]);
});

test("a folder that others could use is closed to them", async () => {
  const scene = openScene();
  mkdirSync(scene.folder);
  chmodSync(scene.folder, 0o755);
  await scene.listen();

  expect(modeOf(scene.folder)).toBe(0o700);
});

test("a folder that is a symbolic link is refused", async () => {
  const scene = openScene();
  const elsewhere = join(scene.root, "elsewhere");
  mkdirSync(elsewhere, { mode: 0o700 });
  symlinkSync(elsewhere, scene.folder);

  await expect(scene.listen()).rejects.toThrow("is not a folder of its own");
  expect(existsSync(join(elsewhere, "socket"))).toBe(false);
});

test("a path longer than a socket takes is refused", async () => {
  const scene = openScene();
  const longFolder = join(scene.root, "a".repeat(100));

  await expect(scene.listen(join(longFolder, "socket"))).rejects.toThrow("bytes long");
  expect(existsSync(longFolder)).toBe(false);
});

test("a socket nobody listens on is replaced", async () => {
  const scene = openScene();
  scene.leaveAStaleSocket();
  const staleSocket = lstatSync(scene.socketPath);
  await scene.listen();

  expect(staleSocket.isSocket()).toBe(true);
  expect(lstatSync(scene.socketPath).ino).not.toBe(staleSocket.ino);
  expect(modeOf(scene.socketPath)).toBe(0o600);
  expect(await scene.post(hook("first", "UserPromptSubmit"))).toBe(200);
});

test("a file that is not a socket is refused and left in place", async () => {
  const scene = openScene();
  mkdirSync(scene.folder);
  writeFileSync(scene.socketPath, "kept");

  await expect(scene.listen()).rejects.toThrow("is not a socket an adapter left behind");
  expect(lstatSync(scene.socketPath).isFile()).toBe(true);
});

test("a symbolic link in the place of the socket is removed, never followed", async () => {
  const scene = openScene();
  const socketOfAnother = join(scene.root, "another");
  const another = Bun.serve({ unix: socketOfAnother, fetch: () => new Response("another") });
  mkdirSync(scene.folder);
  symlinkSync(socketOfAnother, scene.socketPath);
  await scene.listen();

  expect(lstatSync(scene.socketPath).isSocket()).toBe(true);
  expect(modeOf(scene.socketPath)).toBe(0o600);
  expect(await scene.post(hook("first", "UserPromptSubmit"))).toBe(200);
  expect(scene.host.calls).toEqual(["started first claude"]);
  expect(lstatSync(socketOfAnother).isSocket()).toBe(true);
  expect(await (await fetch("http://localhost/", { unix: socketOfAnother })).text()).toBe(
    "another",
  );
  await another.stop(true);
});

test("a symbolic link to nothing in the place of the socket is removed", async () => {
  const scene = openScene();
  mkdirSync(scene.folder);
  symlinkSync(join(scene.root, "nothing"), scene.socketPath);
  await scene.listen();

  expect(lstatSync(scene.socketPath).isSocket()).toBe(true);
});

test("a second listener fails and leaves the first working", async () => {
  const scene = openScene();
  await scene.listen();
  const ownSocket = lstatSync(scene.socketPath);

  await expect(scene.listen()).rejects.toThrow("another adapter is listening");
  expect(lstatSync(scene.socketPath).ino).toBe(ownSocket.ino);
  expect(await scene.post(hook("first", "UserPromptSubmit"))).toBe(200);
  expect(scene.host.calls).toEqual(["started first claude"]);
});

test("the socket is gone once the listener stops", async () => {
  const scene = openScene();
  const stopListening = await scene.listen();
  stopListening();

  expect(existsSync(scene.socketPath)).toBe(false);
});

test("a listener that stops leaves a socket that is no longer its own", async () => {
  const scene = openScene();
  const stopListening = await scene.listen();
  renameSync(scene.socketPath, join(scene.root, "moved"));
  writeFileSync(scene.socketPath, "");
  stopListening();

  expect(existsSync(scene.socketPath)).toBe(true);
});
