import { CONTRACT_VERSION, plugin } from "@blossom/javascript";

const NAME = "Template";
const READY = "Ready";

export const { describe, indicator, command, panel } = plugin({
  describe: () => ({
    contractVersion: CONTRACT_VERSION,
    displayName: NAME,
    contributions: { indicator: true, panel: true },
  }),
  indicator: () => ({ label: NAME, value: READY }),
  panel: () => ({
    title: NAME,
    blocks: [{ block: "chips", chips: [{ label: READY }] }],
  }),
});
