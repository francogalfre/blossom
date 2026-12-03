"use client";

import { Preferences } from "@ui-sdk/react/preferences";
import type { ReactNode } from "react";
import { colorScheme } from "@/lib/preference";

type SchemeProviderProps = {
  children: ReactNode;
};

export function SchemeProvider({ children }: SchemeProviderProps) {
  return <Preferences preferences={[colorScheme]}>{children}</Preferences>;
}
