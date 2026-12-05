import { BatteryMedium, Search, Wifi } from "lucide-react";

export type Application = "Code" | "Blossom" | "Finder";

const menus: Record<Application, readonly string[]> = {
  Code: ["File", "Edit", "Selection", "View", "Go", "Run", "Terminal"],
  Blossom: ["Edit", "Window", "Help"],
  Finder: ["File", "Edit", "View", "Go", "Window", "Help"],
};

const applePath =
  "M12.152 6.896c-.948 0-2.415-1.078-3.96-1.04-2.04.027-3.91 1.183-4.961 3.014-2.117 3.675-.546 9.103 1.519 12.09 1.013 1.454 2.208 3.09 3.792 3.039 1.52-.065 2.09-.987 3.935-.987 1.831 0 2.35.987 3.96.948 1.637-.026 2.676-1.48 3.676-2.948 1.156-1.688 1.636-3.325 1.662-3.415-.039-.013-3.182-1.221-3.22-4.857-.026-3.04 2.48-4.494 2.597-4.559-1.429-2.09-3.623-2.324-4.39-2.376-2-.156-3.675 1.09-4.61 1.09zM15.53 3.83c.843-1.012 1.4-2.427 1.245-3.83-1.207.052-2.662.805-3.532 1.818-.78.896-1.454 2.338-1.273 3.714 1.338.104 2.715-.688 3.559-1.701";

function ControlCenter() {
  return (
    <svg
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.3"
      className="size-3.5"
    >
      <rect x="1" y="2" width="14" height="5" rx="2.5" />
      <circle cx="11.5" cy="4.5" r="1.2" fill="currentColor" />
      <rect x="1" y="9" width="14" height="5" rx="2.5" />
      <circle cx="4.5" cy="11.5" r="1.2" fill="currentColor" />
    </svg>
  );
}

export function MenuBar({ application }: { application: Application }) {
  return (
    <div
      aria-hidden="true"
      className="absolute inset-x-0 top-0 z-30 flex h-10 items-center justify-between bg-surface/30 px-4 text-product-large text-ink backdrop-blur-xl"
    >
      <span className="flex items-center gap-5">
        <svg viewBox="0 0 24 24" fill="currentColor" className="size-3.5 -translate-y-px">
          <path d={applePath} />
        </svg>
        <span className="font-bold">{application}</span>
        {menus[application].map((menu, index) => (
          <span key={menu} className={index < 3 ? "max-sm:hidden" : "max-lg:hidden"}>
            {menu}
          </span>
        ))}
      </span>
      <span className="flex items-center gap-4">
        <Wifi className="size-3.5 max-sm:hidden" />
        <BatteryMedium className="size-4.5" strokeWidth={1.5} />
        <Search className="size-3.5 max-sm:hidden" />
        <span className="max-sm:hidden">
          <ControlCenter />
        </span>
        <span className="tabular-nums">Fri Dec 5 9:41 AM</span>
      </span>
    </div>
  );
}
