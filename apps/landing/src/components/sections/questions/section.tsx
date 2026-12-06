"use client";

import {
  Accordion,
  AccordionContent,
  AccordionItem,
  AccordionTrigger,
} from "@/components/ui/accordion";
import type { Question } from "@/lib/data/questions";

export function QuestionsSection({ questions }: { questions: readonly Question[] }) {
  return (
    <section id="questions" className="bg-surface px-5 py-16">
      <div className="mx-auto grid w-full max-w-site grid-cols-1 gap-8 lg:grid-cols-[1fr_2fr]">
        <h2 className="text-display text-balance text-ink">Questions, answered</h2>
        <Accordion type="multiple" className="border-t border-line">
          {questions.map((item) => (
            <AccordionItem key={item.question} value={item.question}>
              <AccordionTrigger className="text-lead">{item.question}</AccordionTrigger>
              <AccordionContent
                forceMount
                className="max-w-[44rem] pb-5 text-body text-ink-secondary"
              >
                {item.answer}
              </AccordionContent>
            </AccordionItem>
          ))}
        </Accordion>
      </div>
    </section>
  );
}
