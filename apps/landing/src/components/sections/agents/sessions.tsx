import { Logo } from "@/components/ui/logo";
import type { Adapter } from "@/lib/data/adapters";
import type { Status } from "./script";
import { statuses } from "./status";

type SessionsProps = {
  adapter: Adapter;
  sessions: readonly { title: string; status: Status }[];
};

export function Sessions({ adapter, sessions }: SessionsProps) {
  return (
    <ul className="flex h-full flex-col justify-center gap-2">
      {sessions.map((session) => (
        <li
          key={session.title}
          className="flex items-center gap-2.5 rounded-xl bg-notch-raised px-3 py-3"
        >
          <Logo
            name={adapter.name}
            logo={adapter.logo}
            colors={adapter.colors}
            picture={adapter.picture}
            className="size-6 rounded-md"
          />
          <span className="min-w-0 flex-1 truncate">{session.title}</span>
          <span
            className={`rounded-md border px-1.5 text-eyebrow-small transition-colors duration-300 ${statuses[session.status].badge}`}
          >
            {statuses[session.status].label}
          </span>
        </li>
      ))}
    </ul>
  );
}
