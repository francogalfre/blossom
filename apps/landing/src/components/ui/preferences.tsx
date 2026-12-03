"use client";

import { MotionConfig } from "motion/react";
import type { ReactNode } from "react";

type MotionPreferencesProps = {
  children: ReactNode;
};

export function MotionPreferences({ children }: MotionPreferencesProps) {
  return <MotionConfig reducedMotion="user">{children}</MotionConfig>;
}
