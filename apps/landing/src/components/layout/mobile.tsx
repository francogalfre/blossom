"use client";

import { ArrowUpRight, Menu } from "lucide-react";
import Link from "next/link";
import { ButtonLink } from "@/components/ui/button";
import { Sheet, SheetClose, SheetContent, SheetTitle, SheetTrigger } from "@/components/ui/sheet";
import { navigation, type NavigationLink } from "./links";

type MobileLinkProps = {
  link: NavigationLink;
  className: string;
};

function MobileLink({ link, className }: MobileLinkProps) {
  return (
    <SheetClose asChild>
      {link.isExternal ? (
        <a href={link.href} target="_blank" rel="noopener noreferrer" className={className}>
          {link.label}
          <ArrowUpRight aria-hidden="true" className="size-4 text-ink-tertiary" />
        </a>
      ) : (
        <Link href={link.href} className={className}>
          {link.label}
        </Link>
      )}
    </SheetClose>
  );
}

export function MobileMenu() {
  return (
    <Sheet>
      <SheetTrigger
        aria-label="Open menu"
        className="inline-flex size-9 items-center justify-center rounded-card text-ink hover:text-ink-secondary lg:hidden"
      >
        <Menu aria-hidden="true" className="size-5" strokeWidth={1.5} />
      </SheetTrigger>
      <SheetContent className="lg:hidden" aria-describedby={undefined}>
        <div className="flex h-14 shrink-0 items-center">
          <SheetTitle>Menu</SheetTitle>
        </div>
        <nav aria-label="Mobile" className="min-h-0 flex-1 overflow-y-auto">
          <ul className="flex flex-col gap-6 pb-8">
            {navigation.map((entry) =>
              entry.kind === "group" ? (
                <li key={entry.label} className="flex flex-col gap-1">
                  <h3 className="text-caption text-ink-tertiary">{entry.label}</h3>
                  <ul className="flex flex-col">
                    {entry.links.map((link) => (
                      <li key={link.label}>
                        <MobileLink
                          link={link}
                          className="flex items-center gap-1 py-1.5 text-lead text-ink hover:text-ink-secondary"
                        />
                      </li>
                    ))}
                  </ul>
                </li>
              ) : (
                <li key={entry.label}>
                  <MobileLink
                    link={entry}
                    className="flex items-center gap-1 text-lead text-ink hover:text-ink-secondary"
                  />
                </li>
              ),
            )}
          </ul>
        </nav>
        <div className="shrink-0 border-t border-line py-5">
          <ButtonLink href="/download" variant="download" className="w-full">
            Download for macOS
            <span data-slot="download-glyph" aria-hidden="true">
              ⤓
            </span>
          </ButtonLink>
        </div>
      </SheetContent>
    </Sheet>
  );
}
