import Link from "next/link";
import { Logo } from "@/components/ui/logo";
import { adapters, featured } from "@/lib/data/adapters";

const guarantees = [
  {
    identifier: "telemetry",
    title: "Zero Telemetry",
    description: "No accounts, no analytics, no crash reports, no Blossom servers.",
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
        <circle cx="12" cy="12" r="8.5" />
        <path d="m5.9 5.9 12.2 12.2" />
      </svg>
    ),
  },
  {
    identifier: "memory",
    title: "In-Memory Diffs",
    description: "Commands, diffs, and plans live in RAM only while a request waits.",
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
        <rect x="6.5" y="6.5" width="11" height="11" rx="2" />
        <path d="M9.5 3.5v3M14.5 3.5v3M9.5 17.5v3M14.5 17.5v3" />
        <path d="M3.5 9.5h3M3.5 14.5h3M17.5 9.5h3M17.5 14.5h3" />
      </svg>
    ),
  },
  {
    identifier: "consent",
    title: "Explicit Opt-In",
    description: "Acting on sessions, plan limits, and plugin hosts are off by default.",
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
        <rect x="3" y="7.5" width="18" height="9" rx="4.5" />
        <circle cx="8" cy="12" r="2" />
      </svg>
    ),
  },
];

export function PrivacySummary() {
  return (
    <div className="not-prose mb-8 grid grid-cols-1 gap-3 sm:grid-cols-3">
      {guarantees.map((guarantee) => (
        <div
          key={guarantee.identifier}
          className="rounded-card border border-line-subtle bg-card p-4"
        >
          <span className="text-accent">{guarantee.icon}</span>
          <p className="mt-2 text-small font-medium text-ink">{guarantee.title}</p>
          <p className="mt-1 text-caption text-ink-secondary">{guarantee.description}</p>
        </div>
      ))}
    </div>
  );
}

export function AdapterStrip() {
  const remainingCount = adapters.length - featured.length;

  return (
    <div className="not-prose mb-8 rounded-card border border-line-subtle bg-card p-4">
      <div className="grid grid-cols-1 gap-2 sm:grid-cols-2">
        {featured.map((adapter) => (
          <Link
            key={adapter.identifier}
            href={`/docs/adapters/${adapter.identifier}`}
            className="group flex items-center gap-2.5 rounded-panel border border-line-subtle bg-surface px-2.5 py-2 hover:border-line-strong hover:bg-card-hover"
          >
            <Logo
              name={adapter.name}
              logo={adapter.logo}
              colors={adapter.colors}
              picture={adapter.picture}
              className="size-6 rounded-panel"
            />
            <span className="min-w-0 truncate text-caption text-ink group-hover:text-accent">
              {adapter.name}
            </span>
          </Link>
        ))}
      </div>
      <Link
        href="/docs/adapters"
        className="mt-3 inline-flex text-caption text-accent hover:text-accent-hover"
      >
        +{remainingCount} more →
      </Link>
    </div>
  );
}
