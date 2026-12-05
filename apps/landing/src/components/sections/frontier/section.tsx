import type { ComponentType } from "react";
import { ButtonLink } from "@/components/ui/button";
import { Frame } from "@/components/ui/frame";
import { cards, type FrontierCard } from "./data";

const connectedAgents = [
  { name: "Claude Code", state: "Acting" },
  { name: "Codex", state: "Watching" },
  { name: "Gemini CLI", state: "Watching" },
  { name: "OpenCode", state: "Acting" },
];

const launchDetails = [
  { label: "Agent", value: "Claude Code", isCode: false },
  { label: "Works in", value: "A new worktree", isCode: false },
  { label: "Branch", value: "blossom/flaky-notch-tests", isCode: true },
];

const sandboxPermissions = [
  { name: "Network", state: "Off" },
  { name: "Files", state: "Off" },
  { name: "Telemetry", state: "None" },
];

function AgentsPreview() {
  return (
    <div className="flex h-full flex-col justify-center p-4 sm:p-5">
      <div className="overflow-hidden rounded-window border border-line-subtle bg-surface shadow-window">
        <div className="flex items-center justify-between gap-3 border-b border-line-subtle px-3 py-2">
          <span className="text-product text-ink">Agents</span>
          <span className="text-product-small text-ink-mid">28 connected</span>
        </div>
        <ul className="divide-y divide-line-subtle">
          {connectedAgents.map((agent) => (
            <li key={agent.name} className="flex items-center justify-between gap-3 px-3 py-2">
              <span className="flex items-center gap-2 text-product-large text-ink">
                <span className="size-1.5 rounded-full bg-added" />
                {agent.name}
              </span>
              <span className="text-product-small text-ink-mid">{agent.state}</span>
            </li>
          ))}
        </ul>
      </div>
    </div>
  );
}

function ActingPreview() {
  return (
    <div className="flex h-full flex-col justify-center p-4 sm:p-5">
      <div className="overflow-hidden rounded-window border border-line-subtle bg-surface shadow-window">
        <div className="border-b border-line-subtle px-3 py-2 text-product text-ink">
          New session
        </div>
        <p className="px-3 py-2.5 text-product-large text-ink">Fix the flaky notch tests</p>
        <dl className="divide-y divide-line-subtle border-t border-line-subtle">
          {launchDetails.map((detail) => (
            <div key={detail.label} className="flex items-center justify-between gap-3 px-3 py-2">
              <dt className="text-product text-ink-mid">{detail.label}</dt>
              <dd
                className={`truncate text-product-large text-ink ${detail.isCode ? "font-mono" : ""}`}
              >
                {detail.value}
              </dd>
            </div>
          ))}
        </dl>
      </div>
    </div>
  );
}

function PrivacyPreview() {
  return (
    <div className="flex h-full flex-col justify-center p-4 sm:p-5">
      <div className="overflow-hidden rounded-window border border-line-subtle bg-surface shadow-window">
        <div className="flex items-center justify-between gap-3 border-b border-line-subtle px-3 py-2">
          <span className="text-product text-ink">Sandbox</span>
          <span className="text-product-small text-ink-mid">On this Mac</span>
        </div>
        <ul className="divide-y divide-line-subtle">
          {sandboxPermissions.map((permission) => (
            <li key={permission.name} className="flex items-center justify-between gap-3 px-3 py-2">
              <span className="text-product-large text-ink">{permission.name}</span>
              <span className="text-product-small text-ink-mid">{permission.state}</span>
            </li>
          ))}
        </ul>
        <p className="border-t border-line-subtle px-3 py-2 text-product-small text-ink-secondary">
          Request diffs stay in memory
        </p>
      </div>
    </div>
  );
}

const previews: Record<FrontierCard["visual"], ComponentType> = {
  agents: AgentsPreview,
  acting: ActingPreview,
  privacy: PrivacyPreview,
};

export function FrontierSection() {
  return (
    <section id="frontier" className="bg-surface px-5 py-16">
      <div className="mx-auto w-full max-w-site">
        <h2 className="mb-6 text-title text-ink">Stay on the frontier</h2>
        <div className="grid grid-cols-1 items-stretch gap-2.5 xl:grid-cols-3">
          {cards.map((card) => {
            const Preview = previews[card.visual];

            return (
              <article
                key={card.title}
                className="flex h-full flex-col rounded-card border border-line-subtle bg-card p-6"
              >
                <div className="flex grow flex-col">
                  <h3 className="text-body text-ink">{card.title}</h3>
                  <p className="mt-1 text-body text-ink-secondary text-pretty">
                    {card.description}
                  </p>
                  <div className="mt-auto pt-4">
                    <ButtonLink href={card.href} variant="tertiary">
                      {card.linkLabel} <span aria-hidden="true">→</span>
                    </ButtonLink>
                  </div>
                </div>
                <figure className="pt-6" aria-hidden="true">
                  <Frame backdrop={card.backdrop} className="aspect-[4/3] md:aspect-square">
                    <Preview />
                  </Frame>
                </figure>
              </article>
            );
          })}
        </div>
      </div>
    </section>
  );
}
