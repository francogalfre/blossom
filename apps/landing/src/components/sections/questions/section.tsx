import { Accordion } from "@ui-sdk/react/accordion";
import { Reveal } from "@/components/ui/reveal";
import { QuestionEntry } from "./entry";
import { questions } from "./list";
import { SupportCard } from "./support";

export function QuestionsSection() {
  return (
    <section id="questions" className="py-16 sm:py-24 lg:py-40">
      <div className="mx-auto flex w-full max-w-5xl flex-col gap-12 px-6">
        <Reveal className="flex flex-col items-start gap-4">
          <h2 className="text-h3">Questions.</h2>
          <p className="text-body-base text-ink-muted">Short answers, checked against the code.</p>
        </Reveal>
        <div className="grid gap-6 lg:grid-cols-[2fr_3fr] lg:items-stretch">
          <SupportCard />
          <Accordion defaultValue={["free"]} className="flex w-full flex-col gap-3">
            {questions.map((entry, index) => (
              <Reveal key={entry.value} delay={index * 0.05}>
                <QuestionEntry entry={entry} />
              </Reveal>
            ))}
          </Accordion>
        </div>
      </div>
    </section>
  );
}
