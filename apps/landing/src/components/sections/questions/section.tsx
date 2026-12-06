"use client";

import {
  Accordion,
  AccordionContent,
  AccordionItem,
  AccordionTrigger,
} from "@/components/ui/accordion";
import { ButtonLink } from "@/components/ui/button";
import type { Question } from "@/lib/data/questions";
import { repository } from "@/lib/links";

export function QuestionsSection({ questions }: { questions: readonly Question[] }) {
  return (
    <section id="questions" className="bg-surface px-5 py-16">
      <div className="mx-auto grid w-full max-w-site grid-cols-1 gap-8 lg:grid-cols-[1fr_2fr]">
        <div className="flex flex-col items-start gap-4">
          <h2 className="text-display text-balance text-ink">Questions, answered</h2>
          <p className="text-body text-ink-secondary">
            Still curious? Read the{" "}
            <a href="/docs" className="text-ink underline underline-offset-4">
              docs
            </a>{" "}
            or ask on{" "}
            <a
              href={`${repository}/issues`}
              target="_blank"
              rel="noopener noreferrer"
              className="text-ink underline underline-offset-4"
            >
              GitHub
            </a>
            .
          </p>
          <ButtonLink href="/download" variant="primary" size="small">
            Download
          </ButtonLink>
        </div>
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
