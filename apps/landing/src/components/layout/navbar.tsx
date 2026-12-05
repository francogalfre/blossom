import Link from "next/link";
import { Suspense } from "react";
import { ButtonLink } from "@/components/ui/button";
import { DocsIcon, GitHubIcon } from "@/components/ui/icons";
import { Mark } from "@/components/ui/mark";
import { documentation, repository } from "@/lib/links";
import { DesktopMenu } from "./menu";
import { MobileMenu } from "./mobile";
import { RepositoryStars } from "./stars";

export function Navbar() {
  return (
    <header className="sticky top-0 z-50 w-full bg-surface px-5">
      <div className="mx-auto grid h-14 w-full max-w-site grid-cols-[1fr_auto_auto] items-center lg:grid-cols-[auto_1fr_auto]">
        <Link href="/" className="inline-flex items-center gap-2 text-ink">
          <Mark className="size-4.5" />
          <span className="text-body font-semibold tracking-tight uppercase">Blossom</span>
        </Link>
        <div className="hidden justify-center lg:flex">
          <DesktopMenu />
        </div>
        <div className="flex items-center gap-2 justify-self-end">
          <a
            href={repository}
            target="_blank"
            rel="noopener noreferrer"
            aria-label="Blossom on GitHub"
            title="Blossom on GitHub"
            className="inline-flex h-8 items-center gap-2 rounded-full border border-line-strong px-2.5 text-ink hover:bg-card"
          >
            <GitHubIcon className="size-4.5" />
            <Suspense fallback={null}>
              <RepositoryStars />
            </Suspense>
          </a>
          <Link
            href={documentation("README.md")}
            aria-label="Documentation"
            title="Documentation"
            className="inline-flex size-8 items-center justify-center rounded-full border border-line-strong text-ink hover:bg-card max-lg:hidden"
          >
            <DocsIcon className="size-4.5" />
          </Link>
          <ButtonLink href="/download" variant="download" size="small" className="max-sm:hidden">
            Download
          </ButtonLink>
          <MobileMenu />
        </div>
      </div>
    </header>
  );
}
