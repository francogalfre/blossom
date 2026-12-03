"use client";

import { useInView, useReducedMotion, motion, AnimatePresence } from "motion/react";
import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import { Notch } from "@/components/ui/notch";
import { AgentIcon } from "@/components/ui/agent";
import { NotchFooter } from "./footer";
import { NotchHeader } from "./header";
import { Keycap } from "./keycap";

type Item = { group: string; label: string; agent: string | null };

const items: readonly Item[] = [
  { group: "Waiting for you", label: "Which database do I use?", agent: "codex" },
  { group: "Waiting for you", label: "Run the test suite", agent: "claude" },
  { group: "Sessions", label: "Refactor the reducer", agent: "claude" },
  { group: "Sessions", label: "Fix the flaky notch tests", agent: "codex" },
  { group: "Tally", label: "Add one", agent: null },
];

const typedWord = "test";
const typingCycleLength = 10;

export function CommandDemo() {
  const containerReference = useRef<HTMLDivElement>(null);
  const isInView = useInView(containerReference, { once: true, amount: 0.5 });
  const shouldReduceMotion = useReducedMotion();
  const [query, setQuery] = useState("");
  const [hasInteracted, setHasInteracted] = useState(false);
  const [highlightedIndex, setHighlightedIndex] = useState(0);
  const [typedLength, setTypedLength] = useState(0);

  const normalized = query.trim().toLowerCase();
  const visible = items.filter(
    (item) =>
      normalized === "" ||
      item.label.toLowerCase().includes(normalized) ||
      item.group.toLowerCase().includes(normalized),
  );
  const activeIndex = Math.min(highlightedIndex, Math.max(visible.length - 1, 0));
  const shouldType = isInView && !hasInteracted && !shouldReduceMotion;
  const placeholder = shouldType && typedLength > 0 ? typedWord.slice(0, typedLength) : "Search";

  useEffect(() => {
    if (!shouldType) return;
    const timer = setInterval(
      () => setTypedLength((current) => (current + 1) % typingCycleLength),
      350,
    );
    return () => clearInterval(timer);
  }, [shouldType]);

  const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === "ArrowDown") {
      event.preventDefault();
      setHighlightedIndex(Math.min(activeIndex + 1, Math.max(visible.length - 1, 0)));
    }
    if (event.key === "ArrowUp") {
      event.preventDefault();
      setHighlightedIndex(Math.max(activeIndex - 1, 0));
    }
    if (event.key === "Escape") {
      setQuery("");
      setHighlightedIndex(0);
    }
  };

  return (
    <div ref={containerReference}>
      <Notch>
        <NotchHeader label="Command" />
        <div className="flex items-center gap-3 border-b border-notch-line px-5 pb-2">
          <svg
            viewBox="0 0 16 16"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.5"
            strokeLinecap="round"
            className="size-4 shrink-0 text-notch-ink-muted"
            aria-hidden="true"
          >
            <circle cx="7" cy="7" r="4.5" />
            <path d="m10.5 10.5 3 3" />
          </svg>
          <input
            type="text"
            role="combobox"
            aria-label="Search requests, sessions and commands"
            aria-expanded="true"
            aria-controls="command-options"
            aria-activedescendant={visible.length > 0 ? `command-option-${activeIndex}` : undefined}
            value={query}
            placeholder={placeholder}
            onFocus={() => setHasInteracted(true)}
            onChange={(event) => {
              setHasInteracted(true);
              setQuery(event.target.value);
              setHighlightedIndex(0);
            }}
            onKeyDown={onKeyDown}
            className="h-8 min-w-0 flex-1 bg-transparent text-body-base text-notch-ink outline-none placeholder:text-notch-ink-muted"
          />
        </div>
        <ul
          id="command-options"
          role="listbox"
          aria-label="Results"
          className="relative flex h-76 flex-col overflow-hidden px-3 py-2"
        >
          <AnimatePresence initial={false} mode="popLayout">
            {visible.map((item, itemIndex) => {
              const isHeadingShown =
                itemIndex === 0 || visible[itemIndex - 1]?.group !== item.group;
              const isActive = itemIndex === activeIndex;
              return (
                <motion.li
                  key={item.label}
                  layout={!shouldReduceMotion}
                  initial={{ opacity: 0, y: shouldReduceMotion ? 0 : 6 }}
                  animate={{ opacity: 1, y: 0 }}
                  exit={{ opacity: 0 }}
                  transition={{ duration: 0.2, delay: shouldReduceMotion ? 0 : itemIndex * 0.02 }}
                  role="presentation"
                  className="w-full"
                >
                  {isHeadingShown ? (
                    <p className="px-2 pt-2 pb-1 text-eyebrow text-notch-ink-muted">{item.group}</p>
                  ) : null}
                  <div
                    id={`command-option-${itemIndex}`}
                    role="option"
                    aria-selected={isActive}
                    tabIndex={-1}
                    onMouseEnter={() => setHighlightedIndex(itemIndex)}
                    className={`flex items-center gap-3 rounded-lg px-2 py-1.5 text-body-small ${isActive ? "bg-notch-raised" : ""}`}
                  >
                    {item.agent ? (
                      <AgentIcon identifier={item.agent} className="size-6 shrink-0 rounded-md" />
                    ) : (
                      <span
                        aria-hidden="true"
                        className="grid size-6 shrink-0 place-content-center rounded-md bg-notch-raised font-mono text-eyebrow-small"
                      >
                        {item.group.charAt(0)}
                      </span>
                    )}
                    <span className="min-w-0 flex-1 truncate">{item.label}</span>
                    {isActive ? <Keycap>⏎</Keycap> : null}
                  </div>
                </motion.li>
              );
            })}
          </AnimatePresence>
          {visible.length === 0 ? (
            <motion.li
              initial={{ opacity: 0 }}
              animate={{ opacity: 1 }}
              role="presentation"
              className="px-2 py-4 text-body-small text-notch-ink-muted"
            >
              Nothing matches.
            </motion.li>
          ) : null}
        </ul>
        <NotchFooter>
          <span>From any app</span>
          <span className="flex items-center gap-1.5">
            <Keycap>↑↓</Keycap> move <Keycap>esc</Keycap> close
          </span>
        </NotchFooter>
      </Notch>
    </div>
  );
}
