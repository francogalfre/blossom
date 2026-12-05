"use client";

import { animate, motion, useDragControls, useMotionValue } from "motion/react";
import { type ReactNode, type RefObject, useEffect } from "react";

export type WindowFrame = {
  isOpen: boolean;
  isMinimized: boolean;
  isZoomed: boolean;
};

type DesktopWindowProps = {
  label: string;
  frame: WindowFrame;
  layer: number;
  desktop: RefObject<HTMLDivElement | null>;
  placement: string;
  bar: ReactNode;
  onFocus: () => void;
  onMoved: () => void;
  children: ReactNode;
};

const spring = { type: "spring", stiffness: 380, damping: 34 } as const;

export function DesktopWindow({
  label,
  frame,
  layer,
  desktop,
  placement,
  bar,
  onFocus,
  onMoved,
  children,
}: DesktopWindowProps) {
  const controls = useDragControls();
  const x = useMotionValue(0);
  const y = useMotionValue(0);
  const isShown = frame.isOpen && !frame.isMinimized;

  useEffect(() => {
    if (frame.isZoomed) {
      animate(x, 0, spring);
      animate(y, 0, spring);
    }
  }, [frame.isZoomed, x, y]);

  return (
    <motion.section
      aria-label={label}
      inert={!isShown}
      layout
      drag={!frame.isZoomed}
      dragControls={controls}
      dragListener={false}
      dragMomentum={false}
      dragElastic={0}
      dragConstraints={desktop}
      onDragEnd={onMoved}
      onPointerDownCapture={onFocus}
      initial={false}
      animate={isShown ? { opacity: 1, scale: 1 } : { opacity: 0, scale: 0.8 }}
      transition={spring}
      style={{ x, y, zIndex: layer, transformOrigin: "50% 100%" }}
      className={`absolute flex flex-col overflow-hidden rounded-window bg-surface shadow-window ${frame.isZoomed ? "inset-0" : placement} ${isShown ? "" : "pointer-events-none"}`}
    >
      <div
        onPointerDown={(event) => {
          if (!(event.target instanceof Element && event.target.closest("button"))) {
            controls.start(event);
          }
        }}
        className="shrink-0 cursor-grab touch-none active:cursor-grabbing"
      >
        {bar}
      </div>
      {children}
    </motion.section>
  );
}
