import { Reveal } from "@/components/ui/reveal";
import { steps } from "./commands";

type InstallGuideProps = {
  currentStep: number;
};

export function InstallGuide({ currentStep }: InstallGuideProps) {
  return (
    <ol className="flex flex-col gap-2">
      {steps.map((step, index) => (
        <Reveal
          element="li"
          key={step.title}
          delay={index * 0.06}
          className={`flex flex-1 items-start gap-4 rounded-2xl p-5 transition-colors duration-300 ${
            index === currentStep ? "bg-surface-secondary" : ""
          }`}
        >
          <span
            className={`flex size-7 shrink-0 items-center justify-center rounded-full text-button-small tabular-nums transition-colors duration-300 ${
              index <= currentStep
                ? "bg-surface-invert text-surface"
                : "bg-surface-secondary text-ink-muted"
            }`}
          >
            {index + 1}
          </span>
          <div className="flex flex-col gap-1">
            <h3 className="text-h6">{step.title}</h3>
            <p className="text-body-base text-ink-muted">{step.body}</p>
          </div>
        </Reveal>
      ))}
    </ol>
  );
}
