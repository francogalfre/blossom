import type { Status } from "@/components/notch/status";
import { Tile } from "@/components/notch/tile";
import type { Session } from "./state";

const badgeColors: Record<Status, string> = {
  needs: "bg-attention",
  failed: "bg-failure",
  done: "bg-success",
  working: "bg-success",
};

type StackProps = {
  sessions: readonly Session[];
  badge: Status | undefined;
};

const maximumTiles = 3;

export function Stack({ sessions, badge }: StackProps) {
  const shown = sessions.slice(0, maximumTiles);
  const hidden = sessions.length - shown.length;
  return (
    <span className="flex items-center gap-1.5">
      <span className="flex items-center -space-x-1.5">
        {shown.map((session) => (
          <Tile
            key={session.story.agent}
            agent={session.story.agent}
            className="size-5 rounded-tile outline-2 outline-black"
          />
        ))}
      </span>
      {hidden > 0 ? <span className="text-product-small text-white/60">+{hidden}</span> : null}
      {badge !== undefined ? (
        <span className={`size-1.5 rounded-full ${badgeColors[badge]}`} />
      ) : null}
    </span>
  );
}
