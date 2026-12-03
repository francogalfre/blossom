"use client";

import { motion } from "motion/react";
import { Flipbook } from "@/components/ui/flipbook";
import { Scene } from "@/components/ui/scene";
import { repository } from "@/lib/links";
import { flower } from "@/lib/sprites/flower";

const button =
  "inline-flex h-10 items-center rounded-full px-5 text-button-small transition duration-200 ease-out hover:-translate-y-px active:translate-y-0 active:scale-97 hover:opacity-85";

export function ClosingSection() {
  return (
    <section id="closing" className="pb-24 lg:pb-32">
      <div className="mx-auto w-full max-w-5xl px-6">
        <motion.div
          initial={{ opacity: 0, y: 32, scale: 0.97 }}
          whileInView={{ opacity: 1, y: 0, scale: 1 }}
          viewport={{ once: true, margin: "0px 0px -10% 0px" }}
          transition={{ duration: 0.9, ease: [0.22, 1, 0.36, 1] }}
        >
          <Scene tone="bloom" backdrop="meadow">
            <span aria-hidden="true" className="absolute inset-0 -z-10 bg-black/35" />
            <div className="flex flex-col items-center gap-8 px-6 py-20 text-center text-white lg:py-28">
              <Flipbook frames={flower} className="w-16 animate-hover" />
              <h2 className="max-w-2xl text-display">Let your agents wait in the notch.</h2>
              <div className="flex flex-wrap justify-center gap-3">
                <a href="#install" className={`${button} bg-black text-white`}>
                  Get Blossom
                </a>
                <a href={repository} className={`${button} bg-white/80 text-black backdrop-blur`}>
                  Star on GitHub
                </a>
              </div>
            </div>
          </Scene>
        </motion.div>
      </div>
    </section>
  );
}
