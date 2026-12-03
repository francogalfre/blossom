import { Sprite, type SpriteArt } from "../_components/sprite";
import { gear } from "../_sprites/gear";
import { arrow, block, check, lock, plug, question, terminal } from "../_sprites/icons";
import { Pipes } from "./_components/pipes";
import { Screen } from "./_components/screen";

type Chip = {
  label: string;
  art: SpriteArt;
};

const arrivals: readonly Chip[] = [
  { label: "Permission request", art: lock },
  { label: "Question", art: question },
  { label: "Session done", art: check },
  { label: "Pipeline stopped", art: gear[0] },
  { label: "Plugin indicator", art: plug },
];

const answers: readonly Chip[] = [
  { label: "Allow or reject", art: check },
  { label: "Choose an option", art: question },
  { label: "Open the run on GitHub", art: arrow },
  { label: "Go to its terminal", art: terminal },
  { label: "Run a command", art: block },
];

const list =
  "flex flex-wrap justify-center gap-4 lg:h-full lg:flex-col lg:flex-nowrap lg:justify-around lg:gap-0";

const dot = "absolute top-1/2 size-1 -translate-y-1/2 bg-ink-muted";

function Chips({ chips, label, align }: { chips: readonly Chip[]; label: string; align: string }) {
  return (
    <ul aria-label={label} className={`${list} ${align}`}>
      {chips.map((chip) => (
        <li
          key={chip.label}
          className="relative flex h-10 items-center gap-3 border border-line bg-surface px-3 text-body-large"
        >
          <span className={`${dot} -left-2.5`} />
          <Sprite art={chip.art} className="w-5" />
          {chip.label}
          <span className={`${dot} -right-2.5`} />
        </li>
      ))}
    </ul>
  );
}

export function HubSection() {
  return (
    <section className="overflow-hidden bg-surface-secondary px-4 py-20 md:py-32">
      <h2 className="mx-auto max-w-3xl text-center text-h3">
        Everything that needs you lands in one place.
      </h2>
      <p className="mx-auto mt-6 max-w-xl text-center text-body-large text-ink-muted">
        A request opens in the notch without taking the keyboard. You keep typing where you were,
        and answer when you choose. When two or more things need you, one list gathers them, what
        needs you first.
      </p>
      <div className="mx-auto mt-10 grid max-w-7xl gap-8 lg:mt-20 lg:grid-cols-[1fr_8rem_auto_8rem_1fr] lg:gap-3">
        <Chips chips={arrivals} label="What reaches the notch" align="lg:items-end" />
        <Pipes count={arrivals.length} direction="in" />
        <Screen />
        <Pipes count={answers.length} direction="out" />
        <Chips chips={answers} label="What you do from it" align="lg:items-start" />
      </div>
    </section>
  );
}
