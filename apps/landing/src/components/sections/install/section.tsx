import { Reveal } from "@/components/ui/reveal";
import { documentation } from "@/lib/links";
import { InstallTerminal } from "./terminal";

export function InstallSection() {
  return (
    <section id="install" className="py-28 lg:py-40">
      <Reveal className="mx-auto flex w-full max-w-5xl flex-col gap-8 px-6">
        <InstallTerminal>
          <div className="flex flex-col items-start gap-4">
            <h2 className="max-w-md text-h3">From clone to notch in two minutes.</h2>
            <p className="text-body-base text-ink-muted">Apple silicon, macOS 14 or later.</p>
          </div>
        </InstallTerminal>
        <p className="text-body-base text-ink-muted">
          Homebrew arrives with the first release.{" "}
          <a href={documentation("installation.md")} className="text-ink underline">
            Read the installation guide
          </a>
        </p>
      </Reveal>
    </section>
  );
}
