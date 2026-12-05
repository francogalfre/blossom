import type { Metadata } from "next";
import { ButtonLink } from "@/components/ui/button";
import { Mark } from "@/components/ui/mark";

export const metadata: Metadata = {
  title: "Page not found",
  robots: { index: false, follow: false },
};

export default function NotFound() {
  return (
    <main className="mx-auto flex min-h-svh w-full max-w-site flex-col items-center justify-center gap-5 px-5 py-24 text-center">
      <Mark className="size-8 text-ink" />
      <p className="text-small text-ink-secondary">Error 404</p>
      <h1 className="text-display text-balance text-ink">Page not found.</h1>
      <p className="max-w-md text-body text-ink-secondary">
        The address may be mistyped, or the page may have moved.
      </p>
      <div className="pt-2">
        <ButtonLink href="/" variant="primary">
          Back to Blossom
        </ButtonLink>
      </div>
    </main>
  );
}
