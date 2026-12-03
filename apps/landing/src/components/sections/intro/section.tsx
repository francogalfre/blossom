"use client";

import { motion } from "motion/react";
import type { ReactNode } from "react";
import { Flipbook } from "@/components/ui/flipbook";
import { Sprite } from "@/components/ui/sprite";
import { bee } from "@/lib/sprites/bee";
import { check, question } from "@/lib/sprites/icons";
import { mark } from "@/lib/sprites/mark";

const inline = "inline-block w-[0.7em] align-middle";

const tokens: ReactNode[] = [
  "Your",
  "agents",
  "ask",
  <span key="question">
    <Sprite art={question} className={`${inline} text-ink`} />.
  </span>,
  "Blossom",
  "brings",
  "it",
  "to",
  "the",
  "notch",
  <span key="mark">
    <Sprite art={mark} className={inline} />,
  </span>,
  "and",
  "you",
  "answer",
  <Sprite key="check" art={check} className={inline} />,
  "without",
  "leaving",
  "what",
  "you",
  "were",
  "doing",
  <span key="bee">
    <Flipbook frames={bee} className={`${inline} w-[0.9em]`} />.
  </span>,
];

export function IntroSection() {
  return (
    <section className="mx-auto w-full max-w-5xl px-6 pb-24 lg:pb-32">
      <p className="max-w-4xl text-h3">
        {tokens.map((token, index) => (
          <motion.span
            key={index}
            initial={{ opacity: 0.15 }}
            whileInView={{ opacity: 1 }}
            viewport={{ once: true, margin: "0px 0px -15% 0px" }}
            transition={{ duration: 0.5, delay: index * 0.04 }}
            className="mr-[0.25em] inline-block"
          >
            {token}
          </motion.span>
        ))}
      </p>
    </section>
  );
}
