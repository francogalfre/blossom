import { DocsLayout } from "fumadocs-ui/layouts/notebook";
import type { ReactNode } from "react";
import { DocsProvider } from "@/components/docs/provider";
import { Mark } from "@/components/ui/mark";
import { LogoSymbols } from "@/components/ui/symbols";
import { docsSource } from "@/lib/docs/source";
import { repository } from "@/lib/links";

type DocsRootLayoutProps = {
  children: ReactNode;
};

export default function DocsRootLayout({ children }: DocsRootLayoutProps) {
  return (
    <DocsProvider>
      <LogoSymbols />
      <DocsLayout
        tree={docsSource.getPageTree()}
        tabMode="navbar"
        sidebar={{ collapsible: false }}
        themeSwitch={{ enabled: false }}
        githubUrl={repository}
        nav={{
          mode: "top",
          title: (
            <span className="inline-flex items-center gap-2 text-ink">
              <Mark className="size-4.5" />
              <span className="text-body font-semibold tracking-tight uppercase">Blossom</span>
            </span>
          ),
          url: "/",
        }}
        links={[
          { text: "Home", url: "/" },
          { text: "Download", url: "/download" },
        ]}
      >
        {children}
      </DocsLayout>
    </DocsProvider>
  );
}
