import { listings } from "@/lib/data/adapters";
import { documentation } from "@/lib/links";

export type Question = {
  value: string;
  question: string;
  answer: string;
  source?: { href: string; label: string };
};

const agentNames = listings.map((listing) => listing.name).join(", ");

export const questions: readonly Question[] = [
  {
    value: "free",
    question: "Is it free?",
    answer: "Yes. Open source under the MIT license, with no account.",
  },
  {
    value: "agents",
    question: "Which agents does it support?",
    answer: `${agentNames}. Any other agent or harness works through the open protocol: versioned JSON-RPC 2.0 over stdio.`,
  },
  {
    value: "focus",
    question: "Does it steal focus while I type?",
    answer:
      "No. A panel that opens by itself never takes the keyboard. Keys work only after you hover, click or use the global shortcut.",
  },
  {
    value: "network",
    question: "What does it send over the network?",
    answer:
      "Nothing of its own: no telemetry, no analytics, no server. It reaches the network only for the catalog, a plugin you granted a host, or an adapter you added.",
    source: { href: documentation("privacy.md"), label: "Read the privacy guide" },
  },
  {
    value: "ready",
    question: "Is it ready?",
    answer:
      "It is pre-release. Much of it was not tried by hand yet, and the roadmap says what. Today you install it from source.",
    source: { href: documentation("roadmap/README.md"), label: "See the roadmap" },
  },
];
