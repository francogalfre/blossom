"use client";

import { motion } from "motion/react";
import { type ReactNode, useLayoutEffect, useRef, useState } from "react";

const spring = { type: "spring", stiffness: 320, damping: 34 } as const;

export function SmoothHeight({ children }: { children: ReactNode }) {
  const content = useRef<HTMLDivElement>(null);
  const [height, setHeight] = useState<number | "auto">("auto");

  useLayoutEffect(() => {
    const element = content.current;
    if (element === null) {
      return;
    }
    const observer = new ResizeObserver(() => setHeight(element.offsetHeight));
    observer.observe(element);
    return () => observer.disconnect();
  }, []);

  return (
    <motion.div
      initial={false}
      animate={{ height }}
      transition={spring}
      className="overflow-hidden"
    >
      <div ref={content}>{children}</div>
    </motion.div>
  );
}
