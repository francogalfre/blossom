import { docsImages } from "@/lib/docs/images";
import { ZoomImage } from "./zoom";

const workflowCaptures = [
  {
    identifier: "peek",
    image: docsImages["peek.png"],
    alternative: "Peek mode listing the sessions of two agents",
    title: "1. Glance in Peek",
    description: "See active agents, git branches, and plugin indicators under the pointer.",
  },
  {
    identifier: "request",
    image: docsImages["request.png"],
    alternative: "A permission request waiting in the notch",
    title: "2. Approve in Place",
    description: "Review diffs, commands, and plans without stealing keyboard focus.",
  },
  {
    identifier: "pipeline",
    image: docsImages["pipeline.gif"],
    alternative: "A GitHub Actions run advancing through its stages",
    title: "3. Track Pipelines",
    description: "Watch GitHub Actions stages advance live alongside your coding agents.",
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
              image={capture.image}
              alt={capture.alternative}
              className="h-auto w-full rounded-panel"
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
