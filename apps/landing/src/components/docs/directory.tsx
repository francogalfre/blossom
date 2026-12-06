"use client";

import Link from "next/link";
import { useState } from "react";
import { Logo } from "@/components/ui/logo";
import { adapters } from "@/lib/data/adapters";

export type AdapterDirectoryEntry = {
  identifier: string;
  title: string;
  description: string;
  connection: string;
};

type AdapterDirectoryProps = {
  entries: readonly AdapterDirectoryEntry[];
};

const connectionCategories = ["All", "Hooks", "Extension", "Service", "Pipelines"];

const monogramTileColors = { background: "#ffffff", foreground: "#26251e" };

function matchesQuery(entry: AdapterDirectoryEntry, query: string): boolean {
  if (query.length === 0) {
    return true;
  }

  return [entry.title, entry.description, entry.identifier].some((field) =>
    field.toLowerCase().includes(query),
  );
}

export function AdapterDirectory({ entries }: AdapterDirectoryProps) {
  const [query, setQuery] = useState("");
  const [selectedConnection, setSelectedConnection] = useState("All");

  const normalizedQuery = query.trim().toLowerCase();
  const matchingEntries = entries.filter(
    (entry) =>
      (selectedConnection === "All" || entry.connection === selectedConnection) &&
      matchesQuery(entry, normalizedQuery),
  );

  return (
    <div className="not-prose flex flex-col gap-4">
      <div className="flex flex-col gap-3">
        <input
          type="search"
          value={query}
          onChange={(event) => setQuery(event.target.value)}
          aria-label="Filter adapters"
          placeholder="Filter 28+ adapters..."
          className="w-full rounded-panel border border-line bg-surface px-3.5 py-2 text-small text-ink placeholder:text-ink-tertiary"
        />
        <div className="flex flex-wrap items-center gap-2">
          {connectionCategories.map((category) => (
            <button
              key={category}
              type="button"
              aria-pressed={category === selectedConnection}
              onClick={() => setSelectedConnection(category)}
              className={`rounded-full border px-2.5 py-1 text-caption ${
                category === selectedConnection
                  ? "border-line-strong bg-card-raised text-ink"
                  : "border-line bg-surface text-ink-secondary hover:text-ink"
              }`}
            >
              {category}
            </button>
          ))}
          <span className="ml-auto text-caption text-ink-secondary">
            {matchingEntries.length} of {entries.length} adapters
          </span>
        </div>
      </div>

      {matchingEntries.length === 0 ? (
        <p className="rounded-card border border-line-subtle bg-card p-4 text-small text-ink-secondary">
          No adapter matches that filter. Clear the search, or pick another way to connect.
        </p>
      ) : (
        <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
          {matchingEntries.map((entry) => {
            const adapter = adapters.find((candidate) => candidate.identifier === entry.identifier);

            return (
              <Link
                key={entry.identifier}
                href={`/docs/adapters/${entry.identifier}`}
                className="group flex flex-col gap-2.5 rounded-card border border-line-subtle bg-card p-4 hover:border-line-strong hover:bg-card-hover"
              >
                <div className="flex items-center gap-2.5">
                  {adapter === undefined ? (
                    <Logo
                      name={entry.title}
                      logo={undefined}
                      colors={monogramTileColors}
                      picture={entry.identifier === "mock" ? "mock" : undefined}
                      className="size-8 rounded-panel"
                    />
                  ) : (
                    <Logo
                      name={adapter.name}
                      logo={adapter.logo}
                      colors={adapter.colors}
                      picture={adapter.picture}
                      className="size-8 rounded-panel"
                    />
                  )}
                  <span className="min-w-0 flex-1 text-body font-medium text-ink group-hover:text-accent">
                    {entry.title}
                  </span>
                  <span className="shrink-0 rounded-full border border-line bg-surface px-2 py-0.5 text-caption text-ink-secondary">
                    {entry.connection}
                  </span>
                </div>
                <p className="line-clamp-2 text-small text-ink-secondary">{entry.description}</p>
              </Link>
            );
          })}
        </div>
      )}
    </div>
  );
}
