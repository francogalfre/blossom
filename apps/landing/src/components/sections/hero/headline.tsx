"use client";

import "slot-text/style.css";
import { useEffect, useRef } from "react";
import { animateSlotText, buildSlotText } from "slot-text";

type HeroHeadlineProps = {
  text: string;
  className?: string;
};

type WordSegment = {
  word: string;
  offset: number;
};

function splitIntoWords(text: string): WordSegment[] {
  const words = text.split(" ");
  let cursor = 0;

  return words.map((word) => {
    const segment = { word, offset: cursor };
    cursor += word.length + 1;
    return segment;
  });
}

export function HeroHeadline({ text, className = "" }: HeroHeadlineProps) {
  const segments = splitIntoWords(text);
  const elements = useRef<(HTMLSpanElement | null)[]>([]);

  useEffect(() => {
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
      for (const element of elements.current) {
        element?.classList.remove("opacity-0");
      }
      return;
    }

    const timers: number[] = [];

    segments.forEach((segment, index) => {
      const element = elements.current[index];
      if (!element) {
        return;
      }

      buildSlotText(element, segment.word, { rollBy: "character" });
      for (const face of element.querySelectorAll<HTMLElement>(".char-face")) {
        face.style.color = "transparent";
      }
      element.classList.remove("opacity-0");

      const timer = window.setTimeout(
        () => {
          animateSlotText(element, segment.word, {
            direction: "up",
            rollBy: "character",
            skipUnchanged: false,
            stagger: 16,
            duration: 360,
            bounce: 0.5,
            color: "var(--color-accent)",
            colorFade: 320,
          });
        },
        90 + segment.offset * 16,
      );

      timers.push(timer);
    });

    return () => {
      timers.forEach((timer) => window.clearTimeout(timer));
    };
  }, [text]);

  return (
    <h1 data-slot="headline" className={className}>
      <span className="sr-only">{text}</span>
      <span aria-hidden="true" className="inline-flex flex-wrap items-baseline gap-x-[0.26em]">
        {segments.map((segment, index) => (
          <span
            key={`${segment.offset}-${segment.word}`}
            className="opacity-0"
            ref={(node) => {
              elements.current[index] = node;
            }}
          >
            {segment.word}
          </span>
        ))}
      </span>
    </h1>
  );
}
