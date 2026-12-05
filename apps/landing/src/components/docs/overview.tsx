import { ZoomImage } from "./zoom";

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
    <div className="not-prose mt-10">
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
  );
}
