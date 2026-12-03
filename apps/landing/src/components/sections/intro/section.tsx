"use client";

import { motion } from "motion/react";
import type { ReactNode } from "react";
import { Flipbook } from "@/components/ui/flipbook";
import { entrance } from "@/components/ui/reveal";
import { Sprite } from "@/components/ui/sprite";
import { bee } from "@/lib/sprites/bee";
import { bubble } from "@/lib/sprites/bubble";
import { mark } from "@/lib/sprites/mark";
import { tick } from "@/lib/sprites/tick";

function Drawing({ children, motionClass }: { children: ReactNode; motionClass: string }) {
  return (
    <span className="mx-[0.05em] inline-grid h-[1em] w-[1.1em] place-items-center align-[-0.15em]">
      <span className={`grid place-items-center ${motionClass}`}>{children}</span>
    </span>
  );
}

const tokens: ReactNode[] = [
  "Your",
  "agents",
  "ask.",
  <Drawing key="bubble" motionClass="animate-bob">
    <Flipbook frames={bubble} className="w-[0.9em]" />
  </Drawing>,
  "Blossom",
  "brings",
  "it",
  "to",
  "the",
  "notch,",
  <Drawing key="mark" motionClass="animate-bob [animation-delay:-0.3s]">
    <Sprite art={mark} className="w-[0.8em]" />
  </Drawing>,
  "and",
  "you",
  "answer",
  <Drawing key="tick" motionClass="animate-bob [animation-delay:-0.6s]">
    <Flipbook frames={tick} className="w-[0.95em]" />
  </Drawing>,
  "without",
  "leaving",
  "what",
  "you",
  "were",
  "doing.",
  <Drawing key="bee" motionClass="animate-buzz">
    <Flipbook frames={bee} className="w-[1.05em]" />
  </Drawing>,
];

export function IntroSection() {
  return (
    <section className="mx-auto w-full max-w-5xl px-6 py-16 lg:py-24">
      <p className="max-w-4xl text-h3 leading-[1.3]!">
        {tokens.map((token, index) => (
          <motion.span
            key={index}
            initial={
              typeof token === "string" ? { opacity: 0.12, y: 10 } : { opacity: 0, scale: 0.4 }
            }
            whileInView={{ opacity: 1, y: 0, scale: 1 }}
            viewport={{ once: true, margin: "0px 0px -15% 0px" }}
            transition={entrance(index * 0.035)}
            className="mr-[0.25em] inline-block"
          >
            {token}
          </motion.span>
        ))}
      </p>
    </section>
  );
}
