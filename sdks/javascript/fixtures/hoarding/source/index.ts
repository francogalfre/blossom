import { CONTRACT_VERSION, plugin } from "@blossom/javascript";

const manifest = () => ({
  contractVersion: CONTRACT_VERSION,
  displayName: "Hoarding",
  contributions: {
    indicator: true,
    commands: [{ commandId: "go", title: "Go" }],
    panel: true,
  },
});

const kept: ArrayBuffer[] = [];

function hoarded(): never {
  for (;;) {
    kept.push(new ArrayBuffer(1024 * 1024));
  }
}

export const { describe, indicator, command, panel } = plugin({
  describe: manifest,
  indicator: hoarded,
  command: hoarded,
  panel: hoarded,
});
