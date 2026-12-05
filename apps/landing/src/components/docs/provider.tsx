"use client";

import { RootProvider } from "fumadocs-ui/provider/next";
import type { ReactNode } from "react";
import { DocsSearchDialog } from "./search";

type DocsProviderProps = {
  children: ReactNode;
};

export function DocsProvider({ children }: DocsProviderProps) {
  return (
    <RootProvider theme={{ enabled: false }} search={{ SearchDialog: DocsSearchDialog }}>
      {children}
    </RootProvider>
  );
}
