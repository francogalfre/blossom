import { expect, test } from "bun:test";
import type { Host } from "../source/host.ts";
import type { SessionTerminal } from "../source/protocol/session.ts";
import { SessionPlaces } from "../source/session/places.ts";

class PlacingHost {
  readonly places: string[] = [];

  placeSession(sessionId: string, terminal: SessionTerminal): void {
    this.places.push(`${sessionId} in ${terminal.program} ${terminal.device}`);
  }
}

test("a session is placed in the terminal a hook found, once for each change and again once forgotten", () => {
  const host = new PlacingHost();
  const places = new SessionPlaces(host as unknown as Host);
  const terminal = { device: "/dev/ttys004", program: "Apple_Terminal" };

  places.place("first", terminal);
  places.place("first", { ...terminal });
  places.place("first", undefined);
  places.place("second", terminal);
  places.place("first", { ...terminal, program: "tmux" });
  places.forget("first");
  places.place("first", { ...terminal, program: "tmux" });

  expect(host.places).toEqual([
    "first in Apple_Terminal /dev/ttys004",
    "second in Apple_Terminal /dev/ttys004",
    "first in tmux /dev/ttys004",
    "first in tmux /dev/ttys004",
  ]);
});
