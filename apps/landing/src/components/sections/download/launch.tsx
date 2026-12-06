import type { ReactNode } from "react";
import { ButtonLink } from "@/components/ui/button";
import { documentation } from "@/lib/links";

const needs: readonly { label: string; value: ReactNode }[] = [
  { label: "Mac", value: "Apple silicon" },
  { label: "macOS", value: "14 Sonoma or later" },
  {
    label: "First launch",
    value:
      "Blossom is signed ad hoc, not notarized: open it once, then click Open Anyway in System Settings, Privacy & Security. Nothing asks again.",
  },
  { label: "Updates", value: "Blossom updates itself, from Settings, About." },
  {
    label: "Removing it",
    value: (
      <>
        <code className="font-mono text-small">Blossom --uninstall</code> lists what it put on your
        Mac and removes it after you say yes.
      </>
    ),
  },
];

const steps = [
  "Open Blossom: it introduces itself from the notch.",
  "It lists the agents it found on your Mac. Connect them with a click.",
  "Run an agent as you always do. Its session appears as a tile next to the notch.",
  "When an agent needs you, a toast says so, and its request opens in the notch for the agents whose adapter can answer it.",
];

export function LaunchSection() {
  return (
    <section id="launch" className="bg-surface px-5 pt-6 pb-28">
      <div className="mx-auto grid w-full max-w-site grid-cols-1 gap-2.5 lg:grid-cols-2">
        <div className="flex flex-col rounded-card border border-line-subtle bg-card p-6 lg:p-8">
          <h2 className="mb-6 text-display text-balance text-ink">What it needs</h2>
          <dl className="border-t border-line">
            {needs.map((need) => (
              <div
                key={need.label}
                className="grid grid-cols-1 gap-1 border-b border-line py-3.5 sm:grid-cols-[9rem_minmax(0,1fr)] sm:gap-4"
              >
                <dt className="text-body text-ink-secondary">{need.label}</dt>
                <dd className="text-body text-ink text-pretty">{need.value}</dd>
              </div>
            ))}
          </dl>
          <div className="mt-auto pt-8">
            <ButtonLink href={documentation("installation.md")} variant="tertiary">
              Read the installation guide <span aria-hidden="true">→</span>
            </ButtonLink>
          </div>
        </div>
        <div className="flex flex-col rounded-card border border-line-subtle bg-card p-6 lg:p-8">
          <h2 className="mb-6 text-display text-balance text-ink">Your first minute</h2>
          <ol className="border-t border-line">
            {steps.map((step, index) => (
              <li key={step} className="flex items-baseline gap-4 border-b border-line py-3.5">
                <span className="font-mono text-caption text-ink-tertiary tabular-nums">
                  0{index + 1}
                </span>
                <span className="text-body text-ink text-pretty">{step}</span>
              </li>
            ))}
          </ol>
          <div className="mt-auto pt-8">
            <ButtonLink href="/docs/adapters" variant="tertiary">
              See the agents it connects <span aria-hidden="true">→</span>
            </ButtonLink>
          </div>
        </div>
      </div>
    </section>
  );
}
