import { CONTRACT_VERSION, plugin } from "@blossom/javascript";

const manifest = () => ({
  contractVersion: CONTRACT_VERSION,
  displayName: "Huge",
  contributions: {
    indicator: true,
    commands: [{ commandId: "go", title: "Go" }],
    panel: true,
  },
});

const HUGE = "x".repeat(1024 * 1024);

export const { describe, indicator, command, panel } = plugin({
  describe: manifest,
  indicator: () => ({ label: "Huge", value: HUGE }),
  command: () => ({ title: HUGE }),
  panel: () => ({ title: "Huge", blocks: [{ block: "code", text: HUGE }] }),
});
