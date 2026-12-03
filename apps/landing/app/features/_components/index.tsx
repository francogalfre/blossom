"use client";

import { useEffect, useState } from "react";
import { Sprite } from "../../_components/sprite";
import { arrow } from "../../_sprites/icons";

type Entry = {
  identifier: string;
  label: string;
};

export function FeatureIndex({ entries }: { entries: readonly Entry[] }) {
  const [current, setCurrent] = useState(entries[0]?.identifier);

  useEffect(() => {
    const observer = new IntersectionObserver(
      (changes) => {
        const visible = changes.find((change) => change.isIntersecting);
        if (visible !== undefined) {
          setCurrent(visible.target.id);
        }
      },
      { rootMargin: "-45% 0px -45% 0px" },
    );
    for (const entry of entries) {
      const element = document.getElementById(entry.identifier);
      if (element !== null) {
        observer.observe(element);
      }
    }
    return () => observer.disconnect();
  }, [entries]);

  return (
    <nav aria-label="Features" className="sticky top-20">
      <ul className="divide-y divide-line rounded-xl border border-line">
        {entries.map((entry) => {
          const isCurrent = entry.identifier === current;
          return (
            <li key={entry.identifier}>
              <a
                href={`#${entry.identifier}`}
                aria-current={isCurrent ? "true" : undefined}
                className="flex h-13 items-center justify-between gap-3 px-4 text-button-small text-ink-muted transition-colors hover:text-ink aria-current:text-ink"
              >
                {entry.label}
                {isCurrent ? <Sprite art={arrow} className="w-3.5" /> : null}
              </a>
            </li>
          );
        })}
      </ul>
    </nav>
  );
}
