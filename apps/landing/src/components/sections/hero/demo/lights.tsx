import { Minus, Plus, X } from "lucide-react";
import type { LucideIcon } from "lucide-react";

type LightsProps = {
  name: string;
  onClose: () => void;
  onMinimize?: (() => void) | undefined;
  onZoom?: (() => void) | undefined;
};

type Light = {
  action: string;
  icon: LucideIcon;
  color: string;
  handler: (() => void) | undefined;
};

export function Lights({ name, onClose, onMinimize, onZoom }: LightsProps) {
  const lights: readonly Light[] = [
    { action: "Close", icon: X, color: "bg-window-close", handler: onClose },
    { action: "Minimize", icon: Minus, color: "bg-window-minimize", handler: onMinimize },
    { action: "Zoom", icon: Plus, color: "bg-window-zoom", handler: onZoom },
  ];
  return (
    <span className="group/lights flex items-center gap-2">
      {lights.map(({ action, icon: Icon, color, handler }) => (
        <button
          key={action}
          type="button"
          disabled={handler === undefined}
          onClick={handler}
          aria-label={`${action} ${name}`}
          className={`grid size-3 place-items-center rounded-full ${handler === undefined ? "bg-dot" : color}`}
        >
          {handler === undefined ? null : (
            <Icon
              aria-hidden="true"
              strokeWidth={3.5}
              className="size-2 text-black/55 opacity-0 transition-opacity group-hover/lights:opacity-100"
            />
          )}
        </button>
      ))}
    </span>
  );
}
