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

const named = ["claude", "codex", "gemini"].map((identifier) =>
  adapters.find((adapter) => adapter.identifier === identifier),
);

const ease = [0.22, 1, 0.36, 1] as const;

const container = {
  hidden: {},
  visible: { transition: { staggerChildren: 0.09, delayChildren: 0.1 } },
};

const item = {
  hidden: { opacity: 0, y: 24, filter: "blur(8px)" },
  visible: { opacity: 1, y: 0, filter: "blur(0px)", transition: { duration: 0.7, ease } },
};

const wordClass = "inline-block";

export function HeroSection() {
  return (
    <MotionConfig reducedMotion="user">
      <section id="top" className="mx-auto w-full max-w-5xl px-6 pt-16 pb-16 lg:pt-24">
        <motion.div
          variants={container}
          initial="hidden"
          animate="visible"
          className="flex flex-col items-center gap-6 text-center"
        >
          <h1 className="text-display">
            <span className="sr-only">Your agents, in the notch.</span>
            <span aria-hidden="true" className="block">
              <motion.span variants={item} className={wordClass}>
                Your
              </motion.span>{" "}
              <motion.span variants={item} className={wordClass}>
                agents,
              </motion.span>{" "}
              <motion.span variants={item} className={`${wordClass} align-middle`}>
                <Flipbook frames={flower} className="w-[0.8em] -translate-y-[0.08em]" />
              </motion.span>
              <br />
              <motion.span variants={item} className={wordClass}>
                in
              </motion.span>{" "}
              <motion.span variants={item} className={wordClass}>
                the
              </motion.span>{" "}
              <motion.span variants={item} className={wordClass}>
                notch.
              </motion.span>
            </span>
          </h1>
          <motion.p variants={item} className="max-w-xl text-body-base text-ink-muted">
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
            and your CI wait for you in the MacBook notch. Answer without leaving your editor.
          </motion.p>
          <motion.div variants={item} className="flex flex-wrap items-center justify-center gap-3">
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
          </motion.div>
        </motion.div>
      </section>
    </MotionConfig>
  );
}
