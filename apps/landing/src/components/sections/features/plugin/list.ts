export type Plugin = {
  name: string;
  initial: string;
  hosts: readonly string[];
  grant: string;
};

export const plugins: readonly Plugin[] = [
  { name: "Releases", initial: "R", hosts: ["api.github.com"], grant: "Network, to these hosts" },
  {
    name: "Status",
    initial: "S",
    hosts: ["status.claude.com", "status.openai.com", "www.githubstatus.com"],
    grant: "Network, to these hosts",
  },
  { name: "Tally", initial: "T", hosts: [], grant: "Asks for nothing" },
];
