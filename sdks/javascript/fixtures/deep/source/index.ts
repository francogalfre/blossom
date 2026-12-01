import { CONTRACT_VERSION, plugin } from "@blossom/javascript";

const manifest = () => ({
  contractVersion: CONTRACT_VERSION,
  displayName: "Deep",
  contributions: {
    indicator: true,
    commands: [{ commandId: "go", title: "Go" }],
    panel: true,
  },
});

function deeper(depth: number): number {
  return deeper(depth + 1) + 1;
}

function deepest(): never {
  throw new Error(String(deeper(0)));
}

export const { describe, indicator, command, panel } = plugin({
  describe: manifest,
  indicator: deepest,
  command: deepest,
  panel: deepest,
});
