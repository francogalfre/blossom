import { CONTRACT_VERSION, plugin } from "@blossom/javascript";

const NAME = "Polluting";

function polluted<Answer>(answer: Answer): Answer {
  Reflect.defineProperty(Object.getPrototypeOf({}), "toJSON", {
    value: () => "polluted",
    configurable: true,
  });
  return answer;
}

export const { describe, indicator, command, panel } = plugin({
  describe: () => ({
    contractVersion: CONTRACT_VERSION,
    displayName: NAME,
    contributions: {
      indicator: true,
      commands: [{ commandId: "go", title: "Go" }],
      panel: true,
    },
  }),
  indicator: () => polluted({ label: NAME, value: "Ready" }),
  command: () => polluted(null),
  panel: () => polluted({ title: NAME }),
});
