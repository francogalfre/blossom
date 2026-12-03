"use client";

import { motion } from "motion/react";
import type { ReactNode } from "react";

const origins = {
  below: { hidden: { y: 28 }, shown: { y: 0 } },
  grow: { hidden: { y: 36, scale: 0.96 }, shown: { y: 0, scale: 1 } },
};

type RevealProps = {
  children: ReactNode;
  delay?: number;
  from?: keyof typeof origins;
  element?: "div" | "li";
  className?: string;
};

export function entrance(delay: number) {
  return {
    type: "spring" as const,
    visualDuration: 0.55,
    bounce: 0.22,
    delay,
    opacity: { duration: 0.45, delay, ease: "easeOut" as const },
  };
}

export function Reveal({
  children,
  delay = 0,
  from = "below",
  element = "div",
  className,
}: RevealProps) {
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
