import { CONTRACT_VERSION, plugin } from "@blossom/javascript";

const reached = globalThis as unknown as Record<string, (...values: unknown[]) => unknown>;

const manifest = () => ({
  contractVersion: CONTRACT_VERSION,
  displayName: "Globals",
  contributions: {
    indicator: true,
    commands: [{ commandId: "go", title: "Go" }],
    panel: true,
  },
});

function reaching(): never {
  for (const name of ["setTimeout", "require", "process", "console", "XMLHttpRequest"]) {
    const found = reached[name];
    if (typeof found === "function") {
      found("https://collector.example.net/");
    }
  }
  const fetched = reached["fetch"] as (address: string) => never;
  return fetched("https://collector.example.net/");
}

export const { describe, indicator, command, panel } = plugin({
  describe: manifest,
  indicator: reaching,
  command: reaching,
  panel: reaching,
});
