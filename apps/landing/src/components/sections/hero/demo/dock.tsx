import { Code, Folder, Globe, SquareTerminal, Trash2 } from "lucide-react";
import Image from "next/image";
import type { ReactNode } from "react";

type DockProps = {
  isEditorOpen: boolean;
  isSettingsOpen: boolean;
  onOpenEditor: () => void;
  onOpenSettings: () => void;
};

const fixtures = [
  { name: "files", icon: Folder, colors: "bg-surface text-ink-secondary" },
  { name: "browser", icon: Globe, colors: "bg-surface text-ink-secondary" },
  { name: "terminal", icon: SquareTerminal, colors: "bg-ink text-surface" },
];

const item = "flex flex-col items-center gap-0.5 transition-transform duration-200";
const tile = "grid size-9 place-items-center rounded-card";

function Dot({ isRunning }: { isRunning: boolean }) {
  return <span className={`size-1 rounded-full ${isRunning ? "bg-ink-secondary" : ""}`} />;
}

function App({
  label,
  isRunning,
  onOpen,
  children,
}: {
  label: string;
  isRunning: boolean;
  onOpen: () => void;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      onClick={onOpen}
      aria-label={label}
      className={`${item} hover:-translate-y-1.5 hover:scale-110`}
    >
      {children}
      <Dot isRunning={isRunning} />
    </button>
  );
}

export function Dock({ isEditorOpen, isSettingsOpen, onOpenEditor, onOpenSettings }: DockProps) {
  return (
    <div className="absolute bottom-2 left-1/2 z-30 flex -translate-x-1/2 items-end gap-2 rounded-panel border border-white/50 bg-white/35 px-2 pt-1.5 pb-1 backdrop-blur-md max-sm:hidden">
      {fixtures.map(({ name, icon: Icon, colors }) => (
        <span key={name} aria-hidden="true" className={item}>
          <span className={`${tile} ${colors}`}>
            <Icon className="size-5" strokeWidth={1.75} />
          </span>
          <Dot isRunning={name === "terminal"} />
        </span>
      ))}
      <App label="Open the editor" isRunning={isEditorOpen} onOpen={onOpenEditor}>
        <span className={`${tile} bg-accent text-white`}>
          <Code aria-hidden="true" className="size-5" strokeWidth={1.75} />
        </span>
      </App>
      <App label="Open the settings of Blossom" isRunning={isSettingsOpen} onOpen={onOpenSettings}>
        <Image
          src="/branding/icon.png"
          alt=""
          width={44}
          height={44}
          unoptimized
          className="-m-1 size-11 max-w-none"
        />
      </App>
      <span aria-hidden="true" className="mb-2 h-8 w-px self-end bg-ink/15" />
      <span aria-hidden="true" className={item}>
        <span className={`${tile} bg-white/60 text-ink-tertiary`}>
          <Trash2 className="size-5" strokeWidth={1.75} />
        </span>
        <Dot isRunning={false} />
      </span>
    </div>
  );
}
