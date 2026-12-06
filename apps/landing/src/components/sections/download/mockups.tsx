import { ArrowRight, Folder } from "lucide-react";
import Image from "next/image";
import type { ReactNode } from "react";
import { brewInstallCommand } from "./data";

function Window({ title, children }: { title: string; children: ReactNode }) {
  return (
    <div
      aria-hidden="true"
      className="w-full overflow-hidden rounded-window bg-surface shadow-window"
    >
      <div className="flex items-center gap-1.5 border-b border-line-subtle px-3 py-2">
        <span className="size-2 rounded-full bg-dot" />
        <span className="size-2 rounded-full bg-dot" />
        <span className="size-2 rounded-full bg-dot" />
        <span className="ml-2 truncate text-caption text-ink-tertiary">{title}</span>
      </div>
      {children}
    </div>
  );
}

function Prompt({ children }: { children: ReactNode }) {
  return (
    <p className="flex gap-2 text-ink">
      <span className="text-ink-tertiary">$</span>
      <span className="truncate">{children}</span>
    </p>
  );
}

export function BrewMockup() {
  return (
    <Window title="zsh">
      <div className="flex flex-col gap-1.5 p-3.5 font-mono text-caption">
        <Prompt>{brewInstallCommand}</Prompt>
        <p className="text-ink-secondary">==&gt; Tapping galfrevn/blossom</p>
        <p className="text-ink-secondary">==&gt; Installing Cask blossom</p>
        <p className="truncate text-ink-secondary">==&gt; Moving App to /Applications</p>
        <p className="flex gap-2 text-ink">
          <span className="text-added">✓</span>
          blossom was successfully installed
        </p>
      </div>
    </Window>
  );
}

export function ArchiveMockup() {
  return (
    <Window title="Downloads">
      <div className="flex items-center justify-center gap-6 px-4 py-7">
        <span className="flex flex-col items-center gap-1.5">
          <Image
            src="/branding/icon.png"
            alt=""
            width={64}
            height={64}
            unoptimized
            className="size-14"
          />
          <span className="rounded-card bg-accent px-1.5 text-caption text-white">Blossom.app</span>
        </span>
        <ArrowRight className="size-4 text-ink-tertiary" />
        <span className="flex flex-col items-center gap-1.5">
          <span className="grid size-14 place-items-center">
            <Folder className="size-12 fill-card-deep text-ink-tertiary" strokeWidth={1.2} />
          </span>
          <span className="text-caption text-ink">Applications</span>
        </span>
      </div>
    </Window>
  );
}

export function SourceMockup() {
  return (
    <Window title="zsh">
      <div className="flex flex-col gap-1.5 p-3.5 font-mono text-caption">
        <Prompt>git clone galfrevn/blossom</Prompt>
        <Prompt>bun install && bun run bootstrap</Prompt>
        <Prompt>bun run build</Prompt>
        <p className="flex gap-2 text-ink">
          <span className="text-added">✓</span>
          Blossom Development.app
        </p>
      </div>
    </Window>
  );
}
