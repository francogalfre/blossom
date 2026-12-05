import { DocsLayout } from "fumadocs-ui/layouts/notebook";
import type { ReactNode } from "react";
import { DocsProvider } from "@/components/docs/provider";
import { NavbarActions } from "@/components/layout/actions";
import { Mark } from "@/components/ui/mark";
import { LogoSymbols } from "@/components/ui/symbols";
import { docsSource } from "@/lib/docs/source";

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
        nav={{
          mode: "top",
          title: (
            <span className="inline-flex items-center gap-2 text-ink">
              <Mark className="size-4.5" />
              <span className="font-display text-body font-semibold tracking-tight uppercase">
                Blossom
              </span>
            </span>
          ),
          url: "/",
        }}
        links={[
          {
            type: "custom",
            secondary: true,
            children: (
              <div className="-me-2">
                <NavbarActions isInDocumentation />
              </div>
            ),
          },
        ]}
        containerProps={{ className: "[--fd-layout-width:calc(var(--container-site)+3rem)]" }}
      >
        {children}
      </DocsLayout>
    </DocsProvider>
  );
}
