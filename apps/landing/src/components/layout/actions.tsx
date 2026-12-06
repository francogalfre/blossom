import Link from "next/link";
import { Suspense } from "react";
import { ButtonLink } from "@/components/ui/button";
import { DocsIcon, GitHubIcon, HomeIcon } from "@/components/ui/icons";
import { documentation, repository } from "@/lib/links";
import { RepositoryStars } from "./stars";

type NavbarActionsProps = {
  isInDocumentation: boolean;
};

export function NavbarActions({ isInDocumentation }: NavbarActionsProps) {
  const destination = isInDocumentation
    ? { href: "/", label: "Home", icon: <HomeIcon className="size-4" /> }
    : {
        href: documentation("README.md"),
        label: "Documentation",
        icon: <DocsIcon className="size-4" />,
      };

  return (
    <div className="flex items-center gap-2 text-ink-secondary">
      <a
        href={repository}
        target="_blank"
        rel="noopener noreferrer"
        aria-label="Blossom on GitHub"
        title="Blossom on GitHub"
        className="inline-flex h-8 items-center gap-2 rounded-full border border-line-strong px-2.5 hover:bg-card hover:text-ink"
      >
        <GitHubIcon className="size-4" />
        <Suspense fallback={null}>
          <RepositoryStars />
        </Suspense>
      </a>
      <Link
        href={destination.href}
        aria-label={destination.label}
        title={destination.label}
        className="inline-flex size-8 items-center justify-center rounded-full border border-line-strong hover:bg-card hover:text-ink max-lg:hidden"
      >
        {destination.icon}
      </Link>
      <ButtonLink href="/download" variant="download" size="small" className="max-sm:hidden">
        Download
      </ButtonLink>
    </div>
  );
}
