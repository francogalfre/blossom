import { CONTRACT_VERSION, plugin, settings } from "@blossom/javascript";

const NAME = "Numbers";
const RAW = "raw:";

function amount(): string {
  const reply = settings.values();
  return "answered" in reply ? (reply.answered["amount"] ?? "") : "";
}

const answered = plugin({
  describe: () => ({
    contractVersion: CONTRACT_VERSION,
    displayName: NAME,
    contributions: { panel: true },
    settings: [{ key: "amount", title: "Amount", default: "1" }],
  }),
  panel: () => {
    const counted = Number(amount());
    return {
      title: NAME,
      blocks: [
        {
          block: "meters",
          meters: [{ label: "Amount", progress: { completed: counted, total: counted } }],
        },
      ],
    };
  },
});

export const { describe, indicator, command } = answered;

export function panel(): string {
  const written = amount();
  if (!written.startsWith(RAW)) {
    return answered.panel();
  }
  const raw = written.slice(RAW.length);
  return `{"title":"${NAME}","blocks":[{"block":"meters","meters":[{"label":"Amount","progress":{"completed":${raw},"total":${raw}}}]}]}`;
}
