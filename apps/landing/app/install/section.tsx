import { Action } from "../_components/action";
import { documentation } from "../_links/repository";
import { CopyButton } from "./_components/copy";

const ways = [
  {
    label: "With Homebrew, from the first release on",
    lines: ["brew install galfrevn/blossom/blossom"],
  },
  {
    label: "From the source, today",
    lines: [
      "git clone https://github.com/galfrevn/blossom.git",
      "cd blossom",
      "bun install && bun run bootstrap && bun run dev",
    ],
  },
];

export function InstallSection() {
  return (
    <section id="install" className="border-t border-line">
      <div className="mx-auto grid max-w-432 lg:grid-cols-2">
        <div className="flex min-w-0 flex-col items-start gap-6 border-line px-6 py-10 lg:border-r lg:px-10 lg:py-16">
          <p className="flex items-center gap-2 font-mono text-eyebrow text-ink-muted uppercase">
            <span className="size-1.5 animate-blink bg-bloom-400" />
            Pre-release
          </p>
          <h2 className="max-w-xl text-h3">One command, and it lives in your notch.</h2>
          <p className="max-w-xl text-body-large text-ink-muted">
            Blossom runs on a Mac with Apple silicon and macOS 14 or later. It is signed ad hoc and
            not notarized, so macOS asks you to allow its first launch, once.
          </p>
          <Action href={documentation("installation.md")}>Read the installation guide</Action>
        </div>
        <ul className="flex min-w-0 flex-col divide-y divide-line max-lg:border-t max-lg:border-line">
          {ways.map((way) => (
            <li
              key={way.label}
              className="flex flex-1 flex-col justify-center gap-4 px-6 py-10 lg:px-10"
            >
              <p className="font-mono text-eyebrow text-ink-faint uppercase">{way.label}</p>
              <div className="flex items-start justify-between gap-4 rounded-xl border border-line bg-surface-secondary p-4">
                <pre className="min-w-0 overflow-x-auto font-mono text-body-small text-ink-secondary">
                  {way.lines.join("\n")}
                </pre>
                <CopyButton text={way.lines.join("\n")} />
              </div>
            </li>
          ))}
        </ul>
      </div>
    </section>
  );
}
