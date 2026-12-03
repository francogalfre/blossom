import type { ReactNode } from "react";
import { Flipbook } from "@/components/ui/flipbook";
import { Sprite } from "@/components/ui/sprite";
import { crate } from "@/lib/sprites/crate";
import { factory } from "@/lib/sprites/factory";
import { gate } from "@/lib/sprites/gate";
import { hook } from "@/lib/sprites/hook";
import { pointer, question } from "@/lib/sprites/icons";
import { press } from "@/lib/sprites/press";
import { smoke } from "@/lib/sprites/smoke";
import { Belt } from "./belt";

type Station = {
  title: string;
  body: string;
  scene: ReactNode;
};

const floor = "absolute bottom-0 left-1/2 flex -translate-x-1/2 items-end gap-3 md:bottom-3";

const stations: readonly Station[] = [
  {
    title: "An agent works",
    body: "Every agent that runs sits as a tile next to the notch, with a badge for its most urgent state.",
    scene: (
      <span className={floor}>
        <Flipbook frames={press} className="w-24" />
      </span>
    ),
  },
  {
    title: "It needs you",
    body: "A toast says when a session is done, fails or needs you. A permission request or a question opens its panel.",
    scene: (
      <span className={floor}>
        <Flipbook frames={gate} className="w-24" />
        <Sprite art={question} className="mb-14 w-8 animate-blink" />
      </span>
    ),
  },
  {
    title: "You answer in the notch",
    body: "The panel never takes the keyboard. Answer with a click, or with a key once the pointer has been there.",
    scene: (
      <span className="absolute top-0 left-1/2 flex w-44 -translate-x-1/2 flex-col gap-2 rounded-b-2xl bg-notch px-3 pt-2 pb-3 text-notch-ink">
        <span className="font-mono text-eyebrow-small text-notch-ink-muted">Run the tests?</span>
        <span className="flex gap-1.5">
          <span className="grid h-6 flex-1 place-content-center rounded-md bg-notch-raised text-eyebrow-small">
            Reject
          </span>
          <span className="grid h-6 flex-1 place-content-center rounded-md bg-notch-ink text-eyebrow-small text-black">
            Allow
          </span>
        </span>
        <Sprite
          art={pointer}
          className="absolute right-6 -bottom-3 w-3.5 animate-hover text-bloom-500"
        />
      </span>
    ),
  },
  {
    title: "The work goes on",
    body: "The agent takes your answer and keeps going. When a pipeline runs, a toast says whether it passed or where it stopped.",
    scene: (
      <>
        <span className="absolute top-0 left-1/4 flex w-8 animate-hover flex-col items-center">
          <Sprite art={hook} className="w-full" />
          <Sprite art={crate} className="-mt-1 w-7" />
        </span>
        <span className={floor}>
          <span className="relative w-24">
            <Flipbook frames={smoke} className="absolute bottom-full left-[62%] w-5" />
            <Sprite art={factory} className="block w-full" />
          </span>
        </span>
      </>
    ),
  },
];

export function LineSection() {
  return (
    <section aria-labelledby="line" className="border-b border-line">
      <h2 id="line" className="sr-only">
        How a request reaches you
      </h2>
      <div className="relative mx-auto max-w-432">
        <ol className="grid md:grid-cols-4 md:divide-x md:divide-line">
          {stations.map((station, position) => (
            <li key={station.title} className="max-md:border-b max-md:border-line">
              <div
                aria-hidden="true"
                className="relative h-44 overflow-hidden border-b border-line"
              >
                {station.scene}
              </div>
              <div className="flex flex-col gap-3 p-6 lg:p-10">
                <p className="font-mono text-eyebrow text-ink-faint uppercase">
                  Step {position + 1}
                </p>
                <h3 className="text-h5">{station.title}</h3>
                <p className="text-body-base text-ink-muted">{station.body}</p>
              </div>
            </li>
          ))}
        </ol>
        <Belt />
      </div>
    </section>
  );
}
