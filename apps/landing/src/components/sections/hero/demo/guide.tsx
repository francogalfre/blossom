import { Check } from "lucide-react";

export type Progress = {
  hasLaunched: boolean;
  hasPeeked: boolean;
  hasAnswered: boolean;
  hasArranged: boolean;
};

const steps: readonly { key: keyof Progress; title: string; detail: string }[] = [
  {
    key: "hasLaunched",
    title: "Run an agent",
    detail: "Press play beside a task, or run every agent at once.",
  },
  {
    key: "hasPeeked",
    title: "Rest on the notch",
    detail: "Peek lists every session. Click one for its steps.",
  },
  {
    key: "hasAnswered",
    title: "Answer from the notch",
    detail: "Allow with A, reject with D. Your editor keeps the keyboard.",
  },
  {
    key: "hasArranged",
    title: "Make it yours",
    detail: "Drag a window, or change a setting and watch the notch follow.",
  },
];

export function Guide({ progress }: { progress: Progress }) {
  return (
    <ol aria-label="Try it" className="grid gap-x-6 gap-y-4 sm:grid-cols-2 lg:grid-cols-4">
      {steps.map((step, index) => {
        const isDone = progress[step.key];
        return (
          <li key={step.key} className="flex gap-2.5">
            <span
              className={`grid size-5 shrink-0 place-items-center rounded-full border text-caption tabular-nums transition-colors ${
                isDone
                  ? "border-accent bg-accent text-white"
                  : "border-line-strong text-ink-secondary"
              }`}
            >
              {isDone ? <Check aria-hidden="true" className="size-3" strokeWidth={3} /> : index + 1}
            </span>
            <span className="flex flex-col gap-0.5">
              <span
                className={`text-small font-medium transition-colors ${isDone ? "text-ink-secondary" : "text-ink"}`}
              >
                {step.title}
              </span>
              <span className="text-caption text-ink-tertiary">{step.detail}</span>
            </span>
          </li>
        );
      })}
    </ol>
  );
}
