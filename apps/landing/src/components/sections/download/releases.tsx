"use client";

import Link from "next/link";
import {
  Accordion,
  AccordionContent,
  AccordionItem,
  AccordionTrigger,
} from "@/components/ui/accordion";
import { ButtonLink } from "@/components/ui/button";
import { documentation } from "@/lib/links";
import { latestVersion, releases } from "./data";

const releaseLinkClasses =
  "flex items-center justify-between py-3 text-body text-ink hover:opacity-75";

export function ReleasesSection() {
  return (
    <section id="releases" className="bg-surface px-5 py-16 pb-28">
      <div className="mx-auto w-full max-w-site">
        <div className="mb-8 max-w-3xl">
          <h2 className="text-title text-pretty text-ink">
            The Blossom desktop app is available for macOS.
          </h2>
        </div>
        <Accordion
          type="multiple"
          defaultValue={[latestVersion]}
          className="w-full border-t border-line text-ink"
        >
          {releases.map((release) => (
            <AccordionItem key={release.version} value={release.version}>
              <AccordionTrigger>
                <span className="flex items-center gap-2.5">
                  <span className="text-title">{release.version}</span>
                  {release.badge ? (
                    <span className="rounded-full border border-line-strong px-2 py-0.5 text-caption text-ink-secondary">
                      {release.badge}
                    </span>
                  ) : null}
                </span>
              </AccordionTrigger>
              <AccordionContent>
                <div className="pt-2 pb-8">
                  <div className="grid grid-cols-1 gap-2.5 md:grid-cols-3">
                    {release.groups.map((group) => (
                      <div
                        key={group.title}
                        className="flex flex-col rounded-card border border-line-subtle bg-card p-6"
                      >
                        <h3 className="mb-4 text-body font-medium text-ink">{group.title}</h3>
                        <div className="divide-y divide-line">
                          {group.links.map((link) => {
                            const content = (
                              <>
                                {link.label}
                                <span aria-hidden="true" className="text-ink-secondary">
                                  {link.glyph}
                                </span>
                              </>
                            );
                            const isRemote = link.href.startsWith("http");

                            return link.href.startsWith("/") ? (
                              <Link
                                key={link.label}
                                href={link.href}
                                className={releaseLinkClasses}
                              >
                                {content}
                              </Link>
                            ) : (
                              <a
                                key={link.label}
                                href={link.href}
                                target={isRemote ? "_blank" : undefined}
                                rel={isRemote ? "noopener noreferrer" : undefined}
                                className={releaseLinkClasses}
                              >
                                {content}
                              </a>
                            );
                          })}
                        </div>
                      </div>
                    ))}
                  </div>
                  <div className="mt-6">
                    <ButtonLink href={documentation("changelog.md")} variant="tertiary">
                      View release notes <span aria-hidden="true">→</span>
                    </ButtonLink>
                  </div>
                </div>
              </AccordionContent>
            </AccordionItem>
          ))}
        </Accordion>
      </div>
    </section>
  );
}
