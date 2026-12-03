import {
  AccordionHeader,
  AccordionItem,
  AccordionPanel,
  AccordionTrigger,
} from "@ui-sdk/react/accordion";
import type { Question } from "./list";

type QuestionEntryProps = {
  entry: Question;
};

export function QuestionEntry({ entry }: QuestionEntryProps) {
  return (
    <AccordionItem
      value={entry.value}
      className="rounded-2xl bg-surface-secondary px-5 transition duration-200 hover:bg-line"
    >
      <AccordionHeader>
        <AccordionTrigger className="group flex w-full items-center justify-between gap-6 py-5 text-left text-h6">
          {entry.question}
          <span
            aria-hidden="true"
            className="text-h4 leading-none text-ink-muted transition-transform duration-300 group-data-open:rotate-45"
          >
            +
          </span>
        </AccordionTrigger>
      </AccordionHeader>
      <AccordionPanel className="h-(--accordion-panel-height) overflow-hidden transition-[height,opacity] duration-300 data-ending-style:h-0 data-ending-style:opacity-0 data-starting-style:h-0 data-starting-style:opacity-0">
        <div className="flex max-w-2xl flex-col items-start gap-3 pb-5 text-body-base text-ink-muted">
          <p>{entry.answer}</p>
          {entry.source === undefined ? null : (
            <a
              href={entry.source.href}
              className="text-button-small text-ink underline pointer-coarse:py-3"
            >
              {entry.source.label}
            </a>
          )}
        </div>
      </AccordionPanel>
    </AccordionItem>
  );
}
