export type Plugin = {
  name: string;
  initial: string;
  hosts: readonly string[];
  grant: string;
};

export const plugins: readonly Plugin[] = [
  { name: "Releases", initial: "R", hosts: ["api.github.com"], grant: "Network, to these hosts" },
  { name: "Focus", initial: "F", hosts: [], grant: "Alerts · 18:42 left" },
  { name: "Breaks", initial: "B", hosts: [], grant: "Alerts · next break in 42:10" },
];
