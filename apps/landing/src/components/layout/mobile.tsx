"use client";

import {
  Dialog,
  DialogClose,
  DialogContent,
  DialogTitle,
  DialogTrigger,
} from "@ui-sdk/react/dialog";
import Link from "next/link";
import { ButtonLink } from "@/components/ui/button";
import { navigation, type NavigationLink } from "./links";

type MobileLinkProps = {
  link: NavigationLink;
  className: string;
};

function MobileLink({ link, className }: MobileLinkProps) {
  return (
    <DialogClose
      className={className}
      render={
        link.isExternal ? (
          <a href={link.href} target="_blank" rel="noopener noreferrer" />
        ) : (
          <Link href={link.href} />
        )
      }
    >
      {link.label}
      {link.isExternal ? (
        <span aria-hidden="true" className="ml-1 text-ink-tertiary">
          ↗
        </span>
      ) : null}
    </DialogClose>
  );
}

export function MobileMenu() {
  return (
    <Dialog>
      <DialogTrigger
        aria-label="Open menu"
        className="inline-flex size-9 items-center justify-center text-ink hover:text-ink-secondary lg:hidden"
      >
        <svg
          aria-hidden="true"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.125"
          className="size-6"
        >
          <path
            strokeLinecap="round"
            strokeLinejoin="round"
            d="M3.75 6.75h16.5M3.75 12h16.5m-16.5 5.25h16.5"
          />
        </svg>
      </DialogTrigger>
      <DialogContent className="fixed inset-0 flex flex-col bg-surface px-5 lg:hidden">
        <div className="flex h-14 shrink-0 items-center justify-end">
          <DialogClose
            aria-label="Close menu"
            className="inline-flex size-9 items-center justify-center text-title text-ink hover:text-ink-secondary"
          >
            ×
          </DialogClose>
        </div>
        <DialogTitle className="sr-only">Menu</DialogTitle>
        <nav aria-label="Mobile" className="min-h-0 flex-1 overflow-y-auto">
          <ul className="flex flex-col gap-8 pb-8">
            {navigation.map((entry) =>
              entry.kind === "group" ? (
                <li key={entry.label} className="flex flex-col gap-2">
                  <h3 className="text-display text-ink">{entry.label}</h3>
                  <ul className="flex flex-col gap-1">
                    {entry.links.map((link) => (
                      <li key={link.label}>
                        <MobileLink
                          link={link}
                          className="block py-1 text-title text-ink-secondary hover:text-ink"
                        />
                      </li>
                    ))}
                  </ul>
                </li>
              ) : (
                <li key={entry.label}>
                  <MobileLink
                    link={entry}
                    className="block text-display text-ink hover:text-ink-secondary"
                  />
                </li>
              ),
            )}
          </ul>
        </nav>
        <div className="shrink-0 border-t border-line-soft py-5">
          <ButtonLink href="/download" variant="download" className="w-full">
            Download for macOS
            <span data-slot="download-glyph" aria-hidden="true">
              ⤓
            </span>
          </ButtonLink>
        </div>
      </DialogContent>
    </Dialog>
  );
}
