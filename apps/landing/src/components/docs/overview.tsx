import { Card, Cards } from "fumadocs-ui/components/card";
import { ZoomImage } from "./zoom";

const quickStartCards = [
  {
    identifier: "installation",
    title: "Install Blossom",
    description: "Install via Homebrew or release archive on macOS 14+.",
    href: "/docs/installation",
    icon: (
      <svg
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.6"
        strokeLinecap="round"
        strokeLinejoin="round"
        aria-hidden="true"
        className="size-4"
      >
        <path d="M12 3.5v11" />
        <path d="m7.5 10.5 4.5 4.5 4.5-4.5" />
        <path d="M4 16.5v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2" />
      </svg>
    ),
  },
  {
    identifier: "adapters",
    title: "Connect an Agent",
    description: "28 built-in adapters for Claude Code, Codex, OpenCode, and more.",
    href: "/docs/adapters",
    icon: (
      <svg
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.6"
        strokeLinecap="round"
        strokeLinejoin="round"
        aria-hidden="true"
        className="size-4"
      >
        <path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71" />
        <path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71" />
      </svg>
    ),
  },
  {
    identifier: "notch",
    title: "Notch Modes & Workflow",
    description: "Approve diffs, inspect sessions, and steer turns without switching windows.",
    href: "/docs/product/notch",
    icon: (
      <svg
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.6"
        strokeLinecap="round"
        strokeLinejoin="round"
        aria-hidden="true"
        className="size-4"
      >
        <path d="M3 7a2 2 0 0 1 2-2h4v1.5A2.5 2.5 0 0 0 11.5 9h1A2.5 2.5 0 0 0 15 6.5V5h4a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" />
      </svg>
    ),
  },
  {
    identifier: "plugins",
    title: "Build a Plugin",
    description: "Extend the notch with sandboxed Rust, AssemblyScript, or JavaScript plugins.",
    href: "/docs/plugins",
    icon: (
      <svg
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.6"
        strokeLinecap="round"
        strokeLinejoin="round"
        aria-hidden="true"
        className="size-4"
      >
        <path d="M9 3.5V7" />
        <path d="M15 3.5V7" />
        <path d="M6 7h12v4a6 6 0 0 1-12 0z" />
        <path d="M12 17v3.5" />
      </svg>
    ),
  },
];

const workflowCaptures = [
  {
    identifier: "peek",
    source: "/docs/peek.png",
    alternative: "Peek mode listing the sessions of two agents",
    title: "1. Glance in Peek",
    description: "See active agents, git branches, and plugin indicators under the pointer.",
    width: 1000,
    height: 560,
    isAnimated: false,
  },
  {
    identifier: "request",
    source: "/docs/request.png",
    alternative: "A permission request waiting in the notch",
    title: "2. Approve in Place",
    description: "Review diffs, commands, and plans without stealing keyboard focus.",
    width: 1000,
    height: 600,
    isAnimated: false,
  },
  {
    identifier: "pipeline",
    source: "/docs/pipeline.gif",
    alternative: "A GitHub Actions run advancing through its stages",
    title: "3. Track Pipelines",
    description: "Watch GitHub Actions stages advance live alongside your coding agents.",
    width: 800,
    height: 218,
    isAnimated: true,
  },
];

export function DocsOverview() {
  return (
    <>
      <div className="not-prose mb-8 overflow-hidden rounded-window border border-line bg-card p-3">
        <ZoomImage
          src="/docs/hero.gif"
          alt="Blossom running in the MacBook notch"
          width={880}
          height={528}
          unoptimized
          className="h-auto w-full rounded-panel"
        />
        <p className="mt-2.5 text-center text-caption text-ink-secondary">
          The notch stays out of the way until an agent works, finishes, or needs you.
        </p>
      </div>

      <Cards className="not-prose mb-10">
        {quickStartCards.map((card) => (
          <Card
            key={card.identifier}
            icon={card.icon}
            title={card.title}
            description={card.description}
            href={card.href}
          />
        ))}
      </Cards>

      <div className="not-prose mb-10">
        <p className="mb-3 text-caption text-ink-secondary">How Blossom works</p>
        <div className="grid grid-cols-1 gap-3 sm:grid-cols-3">
          {workflowCaptures.map((capture) => (
            <figure
              key={capture.identifier}
              className="rounded-card border border-line-subtle bg-card p-3"
            >
              <ZoomImage
                src={capture.source}
                alt={capture.alternative}
                width={capture.width}
                height={capture.height}
                unoptimized={capture.isAnimated}
                className="h-32 w-full rounded-panel bg-card-raised object-contain"
              />
              <figcaption className="mt-2.5 text-small font-medium text-ink">
                {capture.title}
              </figcaption>
              <p className="mt-1 text-caption text-ink-secondary">{capture.description}</p>
            </figure>
          ))}
        </div>
      </div>
    </>
  );
}
