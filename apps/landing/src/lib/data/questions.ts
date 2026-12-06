import { type Release, releaseDate } from "@/lib/github";
import { agents } from "./adapters";

export type Question = {
  question: string;
  answer: string;
};

const featuredNames = agents.slice(0, 5).map((agent) => agent.name);

function releaseQuestion(release: Release | undefined): Question {
  return {
    question: "Is Blossom released yet?",
    answer: release
      ? `Yes. Blossom ${release.version} came out on ${releaseDate(release)}. Install it with Homebrew or from the download page, and it keeps itself up to date.`
      : "Not yet. Blossom is in pre-release, and for now it is built from source. Once the first version is out, you install it with Homebrew or from the download page, and it keeps itself up to date.",
  };
}

export function questionsFor(release: Release | undefined): readonly Question[] {
  return [
    {
      question: "What is Blossom?",
      answer:
        "Blossom is a free Mac app that turns the MacBook notch into a control center for your AI coding agents. It shows every session at a glance, tells you when one is done, fails or needs you, and, for the agents that allow it, lets you answer their requests without leaving your editor.",
    },
    releaseQuestion(release),
    {
      question: "Which coding agents does Blossom work with?",
      answer: `${featuredNames.join(", ")} and ${agents.length - featuredNames.length} more, each connected with one click. Some have been tried more than others; the guide of each agent says how far.`,
    },
    {
      question: "Is Blossom free, and does it collect data?",
      answer:
        "Blossom is free and open source under the MIT license. It has no account and no telemetry: what your agents do stays on your Mac.",
    },
    {
      question: "Does Blossom work on a Mac without a notch?",
      answer:
        "Yes. On a screen without a notch, such as an external display, Blossom draws one at the top of the screen and works the same. It needs a Mac with Apple silicon and macOS 14 or later.",
    },
    {
      question: "Is there a version for Linux or Windows?",
      answer:
        "It is in development. Blossom runs on macOS today, and the heart of the app is shared by every platform, so Linux and Windows get the same features rather than a rewrite.",
    },
  ];
}
