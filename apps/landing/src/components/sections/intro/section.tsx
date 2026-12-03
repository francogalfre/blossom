"use client";

import { motion } from "motion/react";
import { Fragment, type ReactNode } from "react";
import { Flipbook } from "@/components/ui/flipbook";
import { entrance } from "@/components/ui/reveal";
import { Sprite } from "@/components/ui/sprite";
import { bee } from "@/lib/sprites/bee";
import { bubble } from "@/lib/sprites/bubble";
import { mark } from "@/lib/sprites/mark";
import { tick } from "@/lib/sprites/tick";

const hiddenWord = { opacity: 0.5, y: 10 };

const hiddenDrawing = { opacity: 0, scale: 0.4 };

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

type DrawingProps = {
  children: ReactNode;
  motionClass: string;
};

function Drawing({ children, motionClass }: DrawingProps) {
  return (
    <span className="mx-[0.05em] inline-grid h-[1em] w-[1.1em] place-items-center align-[-0.15em]">
      <span className={`grid place-items-center ${motionClass}`}>{children}</span>
    </span>
  );
}

export function IntroSection() {
  return (
    <section className="mx-auto w-full max-w-5xl px-6 py-12 sm:py-16 lg:py-24">
      <p className="max-w-4xl text-h3 leading-[1.3]!">
        {tokens.map((token, index) => (
          <Fragment key={index}>
            <motion.span
              initial={typeof token === "string" ? hiddenWord : hiddenDrawing}
              whileInView={{ opacity: 1, y: 0, scale: 1 }}
              viewport={{ once: true, margin: "0px 0px -15% 0px" }}
              transition={entrance(index * 0.035)}
              className="inline-block"
            >
              {token}
            </motion.span>{" "}
          </Fragment>
        ))}
      </p>
    </section>
  );
}
