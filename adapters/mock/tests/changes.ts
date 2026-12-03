import { expect, test } from "bun:test";
import { changesOf } from "../source/changes.ts";

test("a session of aurora left three files not committed and any other session says nothing", async () => {
  const changes = await changesOf({ sessionId: "aurora-session", since: 0 });

  expect(changes?.files.map((file) => file.name)).toEqual(["reducer.rs", "peek.rs", "projects.rs"]);
  expect(changes?.files.map((file) => file.change)).toEqual(["modified", "modified", "added"]);
  expect([changes?.added, changes?.removed]).toEqual([96, 31]);
  expect(await changesOf({ sessionId: "borealis-session" })).toBeUndefined();
});
