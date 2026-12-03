import {
  Accordion,
  AccordionHeader,
  AccordionItem,
  AccordionPanel,
  AccordionTrigger,
} from "@ui-sdk/react/accordion";
import { Reveal } from "@/components/ui/reveal";
import { Checker } from "@/components/ui/checker";
import { adapters } from "@/lib/data/adapters";
import { documentation, repository } from "@/lib/links";

const agentNames = adapters.map((adapter) => adapter.name).join(", ");

const questions = [
  {
    value: "free",
    question: "Is it free?",
    answer: "Yes. Open source under the MIT license, with no account.",
  },
  {
    value: "agents",
    question: "Which agents does it support?",
    answer: `${agentNames}. Any other agent or harness works through the open protocol: versioned JSON-RPC 2.0 over stdio.`,
  },
  {
    value: "focus",
    question: "Does it steal focus while I type?",
    answer:
      "No. A panel that opens by itself never takes the keyboard. Keys work only after you hover, click or use the global shortcut.",
  },
  {
    value: "network",
    question: "What does it send over the network?",
    answer:
      "Nothing of its own: no telemetry, no analytics, no server. It reaches the network only for the catalog, a plugin you granted a host, or an adapter you added.",
    href: documentation("privacy.md"),
    link: "Read the privacy guide",
  },
  {
    value: "ready",
    question: "Is it ready?",
    answer:
      "It is pre-release. Much of it was not tried by hand yet, and the roadmap says what. Today you install it from source.",
    href: documentation("roadmap/README.md"),
    link: "See the roadmap",
  },
];

export function QuestionsSection() {
  return (
    <section id="questions" className="py-28 lg:py-40">
      <div className="mx-auto flex w-full max-w-5xl flex-col gap-12 px-6">
        <Reveal className="flex flex-col items-start gap-4">
          <h2 className="text-h3">Questions.</h2>
          <p className="text-body-base text-ink-muted">Short answers, checked against the code.</p>
        </Reveal>
        <div className="grid gap-6 lg:grid-cols-[2fr_3fr] lg:items-stretch">
          <Reveal from="grow" className="grid">
            <div className="relative isolate flex min-h-80 flex-col items-start justify-end gap-5 overflow-hidden rounded-3xl bg-bloom-100 p-8 text-steel-950">
              <div
                aria-hidden="true"
                className="absolute inset-0 -z-10 mask-b-from-30% mask-b-to-80%"
              >
                <Checker seed={4} pattern="blocks" />
              </div>
              <div className="flex flex-col gap-2">
                <p className="text-h4">Still stuck?</p>
                <p className="text-body-base text-steel-700">Open an issue and ask in the open.</p>
              </div>
              <a
                href={`${repository}/issues`}
                className="rounded-full bg-steel-950 px-5 py-2.5 text-button-small text-white transition duration-200 ease-out hover:-translate-y-px hover:bg-bloom-700 active:translate-y-0 active:scale-97"
              >
                Ask on GitHub
              </a>
            </div>
          </Reveal>
          <Accordion defaultValue={["free"]} className="flex w-full flex-col gap-3">
            {questions.map((item, index) => (
              <Reveal key={item.value} delay={index * 0.05}>
                <AccordionItem
                  value={item.value}
                  className="rounded-2xl bg-surface-secondary px-5 transition duration-200 hover:bg-line"
                >
                  <AccordionHeader>
                    <AccordionTrigger className="group flex w-full items-center justify-between gap-6 py-5 text-left text-h6">
                      {item.question}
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
                      <p>{item.answer}</p>
                      {item.href ? (
                        <a href={item.href} className="text-button-small text-ink underline">
                          {item.link}
                        </a>
                      ) : null}
                    </div>
                  </AccordionPanel>
                </AccordionItem>
              </Reveal>
            ))}
          </Accordion>
        </div>
      </div>
    </section>
  );
}
