"use client";

import { motion, useReducedMotion } from "motion/react";
import type { ReactNode } from "react";
import { Scene } from "@/components/ui/scene";

export function DemoFrame({ children }: { children: ReactNode }) {
  const shouldReduceMotion = useReducedMotion();
  return (
    <motion.div
      initial={{ opacity: 0, scale: shouldReduceMotion === true ? 1 : 0.95 }}
      whileInView={{ opacity: 1, scale: 1 }}
      viewport={{ once: true, margin: "0px 0px -10% 0px" }}
      transition={{ duration: 0.9, ease: [0.22, 1, 0.36, 1] }}
    >
      <Scene tone="bloom" seed={7} className="p-6 sm:p-12 lg:p-16">
        {children}
      </Scene>
    </motion.div>
  );
}
