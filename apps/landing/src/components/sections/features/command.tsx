"use client";

import { AnimatePresence, motion, useInView } from "motion/react";
import { useRef, useState, type KeyboardEvent } from "react";
import { Notch } from "@/components/ui/notch";
import { usePrefersReducedMotion } from "@/lib/motion";
import { searchItems } from "./command/items";
import { CommandOption } from "./command/option";
import { useTypedPlaceholder } from "./command/placeholder";
import { SearchIcon } from "./command/search";
import { NotchFooter } from "./footer";
import { NotchHeader } from "./header";
import { Keycap } from "./keycap";

export function CommandDemo() {
  const containerReference = useRef<HTMLDivElement>(null);
  const isInView = useInView(containerReference, { once: true, amount: 0.5 });
  const prefersReducedMotion = usePrefersReducedMotion();
  const [query, setQuery] = useState("");
  const [hasInteracted, setHasInteracted] = useState(false);
  const [highlightedIndex, setHighlightedIndex] = useState(0);
  const placeholder = useTypedPlaceholder(isInView && !hasInteracted && !prefersReducedMotion);

  const visible = searchItems(query);
  const lastIndex = Math.max(visible.length - 1, 0);
  const activeIndex = Math.min(highlightedIndex, lastIndex);

  function search(nextQuery: string) {
    setHasInteracted(true);
    setQuery(nextQuery);
    setHighlightedIndex(0);
  }

  function navigate(event: KeyboardEvent<HTMLInputElement>) {
    if (event.key === "ArrowDown") {
      event.preventDefault();
      setHighlightedIndex(Math.min(activeIndex + 1, lastIndex));
      return;
    }

    if (event.key === "ArrowUp") {
      event.preventDefault();
      setHighlightedIndex(Math.max(activeIndex - 1, 0));
      return;
    }

    if (event.key === "Escape") {
      setQuery("");
      setHighlightedIndex(0);
    }
  }

  return (
    <div ref={containerReference}>
      <Notch>
        <NotchHeader label="Command" />
        <div className="flex items-center gap-3 border-b border-notch-line px-4 -outline-offset-2 outline-notch-ink has-focus-visible:outline-2 sm:px-5">
          <SearchIcon />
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
            onChange={(event) => search(event.target.value)}
            onKeyDown={navigate}
            className="h-11 min-w-0 flex-1 bg-transparent text-body-base text-notch-ink outline-none placeholder:text-notch-ink-muted"
          />
        </div>
        <ul
          id="command-options"
          role="listbox"
          aria-label="Results"
          className="relative flex h-72 flex-col overflow-hidden px-3 py-2"
        >
          <AnimatePresence initial={false} mode="popLayout">
            {visible.map((item, index) => (
              <CommandOption
                key={item.label}
                item={item}
                index={index}
                isHeadingShown={visible[index - 1]?.group !== item.group}
                isActive={index === activeIndex}
                shouldReduceMotion={prefersReducedMotion}
                onHighlight={() => setHighlightedIndex(index)}
              />
            ))}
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
