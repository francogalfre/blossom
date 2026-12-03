import type { Metadata } from "next";
import { Garden } from "@/components/layout/garden";
import { ButtonLink } from "@/components/ui/button";
import { Sprite } from "@/components/ui/sprite";
import { flower } from "@/lib/sprites/flower";

export const metadata: Metadata = {
  title: "Page not found",
  robots: { index: false, follow: false },
};

export default function NotFound() {
  return (
    <div className="flex min-h-svh flex-col">
      <main className="flex flex-1 flex-col items-center justify-center gap-5 px-6 pt-32 pb-10 text-center lg:pt-44">
        <div className="animate-rise">
          <Sprite art={flower[1]} className="w-14" />
        </div>
        <div className="flex animate-rise flex-col gap-3 [animation-delay:80ms]">
          <p className="text-body-small font-medium text-ink-muted">Error 404</p>
          <h1 className="text-h3 text-balance">This page is not in the notch.</h1>
        </div>
        <p className="max-w-md animate-rise text-body-base text-ink-muted [animation-delay:160ms]">
          The address may be mistyped, or the page may have moved.
        </p>
        <div className="animate-rise [animation-delay:240ms]">
          <ButtonLink href="/" variant="primary">
            Back to Blossom
          </ButtonLink>
        </div>
      </main>
      <Garden />
    </div>
  );
}
