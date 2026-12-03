export const commands = [
  "git clone https://github.com/galfrevn/blossom.git",
  "cd blossom",
  "bun install && bun run bootstrap",
  "bun run dev",
];

export const steps = [
  { title: "Clone", body: "Get the source." },
  { title: "Bootstrap", body: "Installs dependencies, the Rust toolchain and the tools." },
  { title: "Run", body: "Builds the app and opens it in your notch." },
  {
    title: "Allow the first launch",
    body: "Signed ad hoc, not notarized: allow it once under Privacy and Security.",
  },
];

const stepOfCommand = [0, 0, 1, 2];

export function stepAfter(finishedCommandCount: number): number {
  return stepOfCommand[finishedCommandCount] ?? steps.length - 1;
}
