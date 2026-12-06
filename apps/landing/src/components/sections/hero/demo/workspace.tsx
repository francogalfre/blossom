"use client";

import { useRef, useState } from "react";
import { Mark } from "@/components/ui/mark";
import { Dock } from "./dock";
import { Editor } from "./editor";
import { Explorer } from "./explorer";
import { Launcher } from "./launcher";
import { Lights } from "./lights";
import { type Application, MenuBar } from "./menubar";
import type { Preferences } from "./preferences";
import { Settings } from "./settings";
import type { DemoAction, DemoState } from "./state";
import { StatusBar } from "./statusbar";
import { TitleBar } from "./titlebar";
import { DesktopWindow, type WindowFrame } from "./window";

type WorkspaceProps = {
  state: DemoState;
  preferences: Preferences;
  dispatch: (action: DemoAction) => void;
  onPreferences: (preferences: Preferences) => void;
  onArranged: () => void;
};

type Program = "editor" | "settings";

const applications: Record<Program, Application> = { editor: "Code", settings: "Blossom" };

const opened: WindowFrame = { isOpen: true, isMinimized: false, isZoomed: false };

export function Workspace({
  state,
  preferences,
  dispatch,
  onPreferences,
  onArranged,
}: WorkspaceProps) {
  const desktop = useRef<HTMLDivElement>(null);
  const [frames, setFrames] = useState<Record<Program, WindowFrame>>({
    editor: opened,
    settings: opened,
  });
  const [order, setOrder] = useState<readonly Program[]>(["editor", "settings"]);
  const isShown = (program: Program) => frames[program].isOpen && !frames[program].isMinimized;
  const focused = order.findLast(isShown);

  function focus(program: Program) {
    setOrder((current) => [...current.filter((other) => other !== program), program]);
  }

  function change(program: Program, frame: Partial<WindowFrame>) {
    setFrames((current) => ({ ...current, [program]: { ...current[program], ...frame } }));
    onArranged();
  }

  function open(program: Program) {
    change(program, { isOpen: true, isMinimized: false });
    focus(program);
  }

  return (
    <div className="absolute inset-0">
      <MenuBar application={focused === undefined ? "Finder" : applications[focused]} />
      <div ref={desktop} className="absolute inset-x-0 top-10 bottom-0">
        <DesktopWindow
          label="Editor"
          frame={frames.editor}
          layer={10 + order.indexOf("editor")}
          desktop={desktop}
          placement="inset-2 sm:top-4 sm:right-5 sm:bottom-12 sm:left-5 lg:right-64"
          onFocus={() => focus("editor")}
          onMoved={onArranged}
          bar={
            <TitleBar
              state={state}
              dispatch={dispatch}
              lights={
                <Lights
                  name="editor"
                  onClose={() => change("editor", { isOpen: false, isZoomed: false })}
                  onMinimize={() => change("editor", { isMinimized: true })}
                  onZoom={() => change("editor", { isZoomed: !frames.editor.isZoomed })}
                />
              }
            />
          }
        >
          <div className="shrink-0 border-b border-line-subtle bg-card p-2 md:hidden">
            <Launcher state={state} dispatch={dispatch} />
          </div>
          <div className="grid min-h-0 flex-1 grid-cols-1 md:grid-cols-[15rem_minmax(0,1fr)]">
            <div className="hidden min-h-0 md:grid">
              <Explorer state={state} dispatch={dispatch} />
            </div>
            <Editor state={state} />
          </div>
          <StatusBar state={state} />
        </DesktopWindow>
        <DesktopWindow
          label="Settings of Blossom"
          frame={frames.settings}
          layer={10 + order.indexOf("settings")}
          desktop={desktop}
          placement="right-6 bottom-16 w-80 max-lg:hidden"
          onFocus={() => focus("settings")}
          onMoved={onArranged}
          bar={
            <div className="relative flex h-10 items-center border-b border-line-subtle bg-card px-3.5">
              <span className="relative z-1">
                <Lights
                  name="settings"
                  onClose={() => change("settings", { isOpen: false })}
                  onMinimize={() => change("settings", { isMinimized: true })}
                />
              </span>
              <span className="pointer-events-none absolute inset-x-0 flex items-center justify-center gap-1.5 text-product-large font-semibold text-ink">
                <Mark className="size-3.5 text-accent" />
                Blossom Settings
              </span>
            </div>
          }
        >
          <Settings
            preferences={preferences}
            onChange={(next) => {
              onPreferences(next);
              onArranged();
            }}
          />
        </DesktopWindow>
        <Dock
          isEditorOpen={frames.editor.isOpen}
          isSettingsOpen={frames.settings.isOpen}
          onOpenEditor={() => open("editor")}
          onOpenSettings={() => open("settings")}
        />
      </div>
    </div>
  );
}
