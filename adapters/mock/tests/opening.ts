import { expect, test } from "bun:test";
import { Opening } from "../source/opening.ts";

test("without arguments two agents are announced and every request keeps its time", () => {
  const opening = new Opening([]);

  expect(opening.agentCount).toBe(2);
  expect(opening.delayOf("plan", 16_000)).toBe(16_000);
});

test("the request named by --first is asked three seconds in and the others keep their time", () => {
  const opening = new Opening(["5", "--first=edit"]);

  expect(opening.agentCount).toBe(5);
  expect(opening.delayOf("edit", 18_000)).toBe(3_000);
  expect(opening.delayOf("plan", 16_000)).toBe(16_000);
});

test("a name the mock does not ask is ignored", () => {
  const opening = new Opening(["--first=deploy"]);

  expect(opening.delayOf("command", 8_000)).toBe(8_000);
});
