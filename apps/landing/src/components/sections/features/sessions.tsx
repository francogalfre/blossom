import { AgentIcon } from "@/components/ui/agent";
import { Notch } from "@/components/ui/notch";
import { NotchFooter } from "./footer";
import { NotchHeader } from "./header";

const sessions = [
  { agent: "claude", title: "Fix the flaky notch tests", trailing: "4 min" },
  { agent: "codex", title: "Name sessions after the prompt", trailing: "Done" },
];

export function SessionsDemo() {
  return (
    <div
      role="img"
      aria-label="Peek in the notch, grouped by project: the plan limits of Claude Code, the project blossom with a session of Claude Code at work and one of Codex done, and the project atlas folded."
    >
      <Notch>
        <NotchHeader label="Grouped by project" />
        <div className="flex flex-col gap-2.5 px-4 pt-1 pb-3 sm:px-5">
          <div className="flex items-center gap-2 text-eyebrow text-notch-ink-muted">
            <AgentIcon identifier="claude" className="size-5 rounded-md" />
            <span className="truncate">Claude Code</span>
            <span className="ml-auto shrink-0 font-mono text-eyebrow-small">
              5 h 62% · week 31%
            </span>
          </div>
          <p className="border-t border-notch-line pt-2.5 text-button-small">blossom</p>
          <ul className="flex flex-col gap-1">
            {sessions.map((session) => (
              <li
                key={session.title}
                className="-mx-2 flex items-center gap-2 rounded-md px-2 py-1 text-body-small first:bg-notch-raised"
              >
                <AgentIcon identifier={session.agent} className="size-5 shrink-0 rounded-md" />
                <span className="truncate">{session.title}</span>
                <span className="ml-auto shrink-0 font-mono text-eyebrow-small text-notch-ink-muted">
                  {session.trailing}
                </span>
              </li>
            ))}
          </ul>
        </div>
        <NotchFooter>
          <span className="truncate">› atlas · 1 session, done yesterday</span>
        </NotchFooter>
      </Notch>
    </div>
  );
}
