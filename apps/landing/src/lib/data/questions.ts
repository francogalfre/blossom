import { agents } from "./adapters";

export type Question = {
  question: string;
  answer: string;
};

const names = agents.map((agent) => agent.name);

export const questions: readonly Question[] = [
  {
    question: "What is Blossom?",
    answer:
      "Blossom is a free, open source (MIT) Mac app that turns the MacBook notch into a control center for AI coding agents. It shows every session of Claude Code, Codex and the other agents you run next to the notch, says when one is done, fails or needs you, and opens permission requests there without taking the keyboard from your editor.",
  },
  {
    question: "Which coding agents does Blossom work with?",
    answer: `Blossom includes adapters for ${names.slice(0, -1).join(", ")} and ${names.at(-1)}, and connects each with one click. Any other agent can connect through an adapter: a small process that speaks JSON-RPC over stdio, in the shapes of the Agent Client Protocol.`,
  },
  {
    question: "How do I get notified when Claude Code finishes or needs me?",
    answer:
      "Connect Claude Code from Blossom with one click: Blossom adds its hooks to the settings of Claude Code, and removes them when you disconnect it. From then on a toast under the notch says when a session is done, fails or needs you, and the tile of each session shows its status.",
  },
  {
    question: "Can I approve permission requests of Claude Code from the notch?",
    answer:
      "Yes. Permission requests and questions of one choice of Claude Code open in the notch, with the diff or the command they would run. Answer with a click, or with A to allow and D to reject once the pointer has rested on the notch. Approvals of Codex and permission requests of OpenCode work the same way, and the guide of each adapter says what it can answer.",
  },
  {
    question: "Is Blossom free, and does it collect data?",
    answer:
      "Blossom is free and open source under the MIT license. It has no account, no server of its own and no telemetry: no analytics and no crash reports. It reaches the network only for the catalog of plugins, a plugin you allowed, an update check you turned on, or an adapter you added.",
  },
  {
    question: "Does Blossom work on a Mac without a notch?",
    answer:
      "Yes. On a screen without a notch, such as an external display, Blossom draws a virtual notch at the top center, as tall as the menu bar, and behaves the same. It needs a Mac with Apple silicon and macOS 14 or later.",
  },
  {
    question: "Is there a version for Linux or Windows?",
    answer:
      "Not yet: Blossom runs on macOS today, and Linux and Windows come next. Its rules live in a Rust core that does not depend on Apple frameworks, so another platform needs a new shell, not a rewrite.",
  },
  {
    question: "Can I extend Blossom with my own tools?",
    answer:
      "Yes. Plugins written in Rust, JavaScript or AssemblyScript add indicators, commands and panels to the notch. They run in a WebAssembly sandbox, with network and file access off until you grant it, and the catalog of Blossom publishes them signed.",
  },
];
