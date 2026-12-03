import { Logo } from "@/components/ui/logo";
import { adapters } from "@/lib/data/adapters";
import { DemoFrame } from "./frame";
import { DemoPlayer } from "./player";

export function DemoSection() {
  return (
    <section id="demo" className="mx-auto w-full max-w-6xl px-6 pb-24 lg:pb-32">
      <DemoFrame>
        <DemoPlayer />
      </DemoFrame>
      <div className="mx-auto mt-6 flex max-w-5xl flex-wrap items-center gap-x-6 gap-y-3 text-body-small text-ink-muted">
        <span>works with</span>
        <ul className="flex flex-wrap gap-x-5 gap-y-2 text-ink">
          {adapters.map((adapter) => (
            <li
              key={adapter.identifier}
              className="flex items-center gap-1.5 transition duration-200 hover:-translate-y-0.5"
            >
              <Logo name={adapter.logo} colors={adapter.colors} className="size-4 rounded" />
              {adapter.name}
            </li>
          ))}
        </ul>
      </div>
    </section>
  );
}
