"use client";

import { motion } from "motion/react";
import type { ReactNode } from "react";

const origins = {
  above: { hidden: { y: -20 }, shown: { y: 0 } },
  below: { hidden: { y: 28, filter: "blur(6px)" }, shown: { y: 0, filter: "blur(0px)" } },
  grow: { hidden: { y: 36, scale: 0.96 }, shown: { y: 0, scale: 1 } },
};

export function entrance(delay: number) {
  const fade = { duration: 0.45, delay, ease: "easeOut" as const };
  return {
    type: "spring" as const,
    visualDuration: 0.55,
    bounce: 0.22,
    delay,
    opacity: fade,
    filter: fade,
  };
}

export function Reveal({
  children,
  delay = 0,
  from = "below",
  element = "div",
  className,
}: {
  children: ReactNode;
  delay?: number;
  from?: keyof typeof origins;
  element?: "div" | "li";
  className?: string;
}) {
  const Element = motion[element];
  return (
    <Element
      initial={{ opacity: 0, ...origins[from].hidden }}
      whileInView={{ opacity: 1, ...origins[from].shown }}
      viewport={{ once: true, margin: "0px 0px -8% 0px" }}
      transition={entrance(delay)}
      className={className}
    >
      {children}
    </Element>
  );
}
