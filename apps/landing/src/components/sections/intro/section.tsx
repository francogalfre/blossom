"use client";

import { motion } from "motion/react";
import type { ReactNode } from "react";
import { Flipbook } from "@/components/ui/flipbook";
import { Sprite } from "@/components/ui/sprite";
import { bee } from "@/lib/sprites/bee";
import { bubble } from "@/lib/sprites/bubble";
import { mark } from "@/lib/sprites/mark";
import { tick } from "@/lib/sprites/tick";

function Drawing({ children, motionClass }: { children: ReactNode; motionClass: string }) {
  return (
    <span className="mx-[0.15em] inline-grid size-[1.4em] place-items-center align-[-0.35em]">
      <span className={`grid place-items-center ${motionClass}`}>{children}</span>
    </span>
  );
}

const tokens: ReactNode[] = [
  "Your",
  "agents",
  "ask.",
  <Drawing key="bubble" motionClass="animate-bob">
    <Flipbook frames={bubble} className="w-[1.1em]" />
  </Drawing>,
  "Blossom",
  "brings",
  "it",
  "to",
  "the",
  "notch,",
  <Drawing key="mark" motionClass="animate-bob [animation-delay:-0.3s]">
    <Sprite art={mark} className="w-[1em]" />
  </Drawing>,
  "and",
  "you",
  "answer",
  <Drawing key="tick" motionClass="animate-bob [animation-delay:-0.6s]">
    <Flipbook frames={tick} className="w-[1.2em]" />
  </Drawing>,
  "without",
  "leaving",
  "what",
  "you",
  "were",
  "doing.",
  <Drawing key="bee" motionClass="animate-buzz">
    <Flipbook frames={bee} className="w-[1.3em]" />
  </Drawing>,
];

export function IntroSection() {
  return (
    <section className="mx-auto w-full max-w-5xl px-6 py-16 lg:py-24">
      <p className="max-w-4xl text-h3 leading-[1.9]!">
        {tokens.map((token, index) => (
          <motion.span
            key={index}
            initial={{ opacity: 0.15 }}
            whileInView={{ opacity: 1 }}
            viewport={{ once: true, margin: "0px 0px -15% 0px" }}
            transition={{ duration: 0.5, delay: index * 0.04 }}
            className="mr-[0.3em] inline-block"
          >
            {token}
          </motion.span>
        ))}
      </p>
    </section>
  );
}
