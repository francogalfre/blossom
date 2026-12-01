import { CONTRACT_VERSION, plugin } from "@blossom/javascript";

const manifest = () => ({
  contractVersion: CONTRACT_VERSION,
  displayName: "Throwing",
  contributions: {
    indicator: true,
    commands: [{ commandId: "go", title: "Go" }],
    panel: true,
  },
});

function thrown(): never {
  throw new TypeError("this plugin throws");
}

export const { describe, indicator, command, panel } = plugin({
  describe: manifest,
  indicator: thrown,
  command: thrown,
  panel: thrown,
});
