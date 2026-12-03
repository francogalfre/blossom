"use client";

import { motion, MotionConfig } from "motion/react";
import { ButtonLink } from "@/components/ui/button";
import { Flipbook } from "@/components/ui/flipbook";
import { Logo } from "@/components/ui/logo";
import { Sprite } from "@/components/ui/sprite";
import { adapters } from "@/lib/data/adapters";
import { repository } from "@/lib/links";
import { flower } from "@/lib/sprites/flower";
import { mark } from "@/lib/sprites/mark";
import { DemoPlayer } from "./player";

const named = ["claude", "codex", "gemini"].map((identifier) =>
  adapters.find((adapter) => adapter.identifier === identifier),
);

const container = {
  hidden: {},
  visible: { transition: { staggerChildren: 0.12, delayChildren: 0.1 } },
};

const item = {
  hidden: { opacity: 0, y: 24, filter: "blur(8px)" },
  visible: {
    opacity: 1,
    y: 0,
    filter: "blur(0px)",
    transition: { duration: 0.7, ease: [0.22, 1, 0.36, 1] as const },
  },
};

export function HeroSection() {
  return (
    <MotionConfig reducedMotion="user">
      <motion.section
        id="top"
        variants={container}
        initial="hidden"
        animate="visible"
        className="mx-auto w-full max-w-5xl px-6 pt-20 pb-24 lg:pt-[24svh] lg:pb-32"
      >
        <div className="flex flex-col gap-8 lg:flex-row lg:items-end lg:justify-between">
          <motion.h1 variants={item} className="text-display">
            They ask.{" "}
            <Flipbook frames={flower} className="w-[0.8em] -translate-y-[0.08em] align-middle" />
            <br />
            You keep typing.
          </motion.h1>
          <motion.div variants={item} className="flex max-w-sm flex-col items-start gap-6">
            <p className="text-body-base text-ink-muted">
              {named.map((adapter) =>
                adapter === undefined ? null : (
                  <span
                    key={adapter.identifier}
                    className="mr-[0.3em] inline-flex items-center gap-[0.3em] align-bottom whitespace-nowrap"
                  >
                    <Logo
                      name={adapter.logo}
                      colors={adapter.colors}
                      className="size-[1.1em] rounded"
                    />
                    {adapter.name},
                  </span>
                ),
              )}
              and your CI wait in the MacBook notch until you are ready to answer.
            </p>
            <div className="flex flex-wrap items-center gap-3">
              <ButtonLink
                href="#install"
                variant="primary"
                leading={<Sprite art={mark} className="w-4" />}
              >
                Get Blossom
              </ButtonLink>
              <ButtonLink href={repository} variant="secondary">
                Star on GitHub
              </ButtonLink>
            </div>
          </motion.div>
        </div>
        <motion.div variants={item} className="mt-12 overflow-hidden rounded-4xl lg:mt-16">
          <DemoPlayer />
        </motion.div>
      </motion.section>
    </MotionConfig>
  );
}
