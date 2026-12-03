import { AgentIcon } from "@/components/ui/agent";
import { Notch } from "@/components/ui/notch";
import { NotchHeader } from "./header";

const waiting = [
  {
    agent: "claude",
    sentence: "Claude Code needs permission",
    project: "blossom · Fix the flaky tests",
  },
  {
    agent: "gemini",
    sentence: "Gemini CLI waits for a confirmation",
    project: "atlas · Move the routes",
  },
  { agent: "actions", sentence: "CI failed at Test", project: "blossom · feature/stages" },
];

export function AttentionDemo() {
  return (
    <div
      role="img"
      aria-label="The notch open on the list of what needs you: a permission request of Claude Code, Gemini CLI waiting for a confirmation and a run of GitHub Actions that failed at Test."
    >
      <Notch>
        <NotchHeader label="Needs you · 3" />
        <ul className="flex flex-col gap-1.5 px-2 pb-3 sm:px-3">
          {waiting.map((item) => (
            <li
              key={item.sentence}
              className="flex items-center gap-2.5 rounded-lg border border-transparent px-2 py-2 first:border-bloom-400 first:bg-notch-raised"
            >
              <AgentIcon identifier={item.agent} className="size-6 shrink-0 rounded-md" />
              <div className="min-w-0">
                <p className="truncate text-body-small">{item.sentence}</p>
                <p className="truncate text-eyebrow-small text-notch-ink-muted">{item.project}</p>
              </div>
            </li>
          ))}
        </ul>
      </Notch>
    </div>
  );
}
