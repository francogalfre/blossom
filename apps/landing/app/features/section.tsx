import type { ReactNode } from "react";
import { Action } from "../_components/action";
import { documentation, file } from "../_links/repository";
import { CommandMockup } from "./_components/command";
import { FeatureIndex } from "./_components/index";
import { Panel, type PanelTone } from "./_components/panel";
import { PeekMockup } from "./_components/peek";
import { PipelineMockup } from "./_components/pipeline";
import { PluginsMockup } from "./_components/plugins";
import { RequestMockup } from "./_components/request";

type Feature = {
  identifier: string;
  label: string;
  title: string;
  body: string;
  tone: PanelTone;
  description: string;
  mockup: ReactNode;
  links: readonly { label: string; href: string }[];
};

const features: readonly Feature[] = [
  {
    identifier: "requests",
    label: "Agents and what they ask",
    title: "Your agents ask. You answer from the notch.",
    body: "The agents that run sit as tiles next to the notch, with a badge for the most urgent state. A permission request or a question opens its panel without taking the keyboard: answer with a click, or with a key once the pointer has been there. A request can show what it would do: the diff of each file it changes, the command it would run or the plan to approve.",
    tone: "bloom",
    description:
      "A permission request in the notch: Borealis asks to edit reducer.rs and shows the diff, one line removed and two added, with Allow once and Reject, and a second agent waiting.",
    mockup: <RequestMockup />,
    links: [{ label: "See the agents", href: "#agents" }],
  },
  {
    identifier: "sessions",
    label: "Sessions",
    title: "Every session, by agent or by project.",
    body: "Peek lists the sessions under the pointer, grouped by agent or by project, and beside Claude Code and Codex how much of the usage limits of their plan they used. Detail shows the steps of a turn and what the agent printed, and takes you to the terminal the session runs in. The limits and the jump to the terminal were not tried with the real tools yet.",
    tone: "sun",
    description:
      "Peek in the notch, grouped by project: the plan limits of Claude Code, the project blossom with a session of Claude Code at work and one of Codex done, and the project atlas folded.",
    mockup: <PeekMockup />,
    links: [{ label: "How peek and detail work", href: documentation("product/notch.md#peek") }],
  },
  {
    identifier: "pipelines",
    label: "Pipelines",
    title: "Your pipelines run. You see where they stop.",
    body: "Runs of GitHub Actions appear next to the agents, with their jobs as stages. Live shows the stage that runs, and a toast says whether the run passed or where it stopped.",
    tone: "sky",
    description:
      "A pipeline in the notch: the run of main is at Package, its third stage of four, and another run failed at Package.",
    mockup: <PipelineMockup />,
    links: [{ label: "Follow your repositories", href: file("adapters/actions/README.md") }],
  },
  {
    identifier: "plugins",
    label: "Plugins",
    title: "You write the plugin. Blossom draws it.",
    body: "A plugin is a WebAssembly module in a sandbox. It adds an indicator, commands to the command bar and a panel of its own, and once you turn on its alerts it can say something in a toast at a time it sets: Focus counts down pomodoros, and Breaks reminds you to stand up or rest your eyes. It reaches the network or your files only once you turn that on in settings.",
    tone: "mint",
    description:
      "Three plugins with their switches on: Focus and Breaks with their alerts, and Releases with the host it may reach. Under them, Focus counts down 18:42 and the next break is in 42:10.",
    mockup: <PluginsMockup />,
    links: [
      { label: "Write a plugin", href: documentation("plugins.md") },
      { label: "What a plugin may ask", href: documentation("permissions.md") },
    ],
  },
  {
    identifier: "keyboard",
    label: "The keyboard",
    title: "One shortcut. Everything in reach.",
    body: "A global shortcut, ⌥ Space by default, opens a command bar that searches the requests waiting for you, the sessions, the commands of your plugins and the actions of Blossom.",
    tone: "violet",
    description:
      "The command bar in the notch: a search for test finds a request waiting and a command of the Tally plugin.",
    mockup: <CommandMockup />,
    links: [{ label: "How the notch behaves", href: documentation("product/notch.md") }],
  },
];

export function FeaturesSection() {
  return (
    <section id="features" className="pt-20 lg:pt-40">
      <h2 className="mx-auto max-w-4xl px-4 text-center text-h3">
        Blossom shows what needs you, and lets you answer in place.
      </h2>
      <div className="mx-auto mt-10 flex max-w-432 border-y border-line lg:mt-20">
        <aside className="hidden w-76 shrink-0 border-r border-line p-10 lg:block">
          <FeatureIndex entries={features} />
        </aside>
        <div className="min-w-0 flex-1 divide-y divide-line lg:mr-10 lg:border-r lg:border-line">
          {features.map((feature, position) => (
            <article
              key={feature.identifier}
              id={feature.identifier}
              className="grid items-center gap-8 p-6 lg:grid-cols-2 lg:gap-10 lg:p-10"
            >
              <div className={position % 2 === 0 ? "lg:order-1" : "lg:order-2"}>
                <h3 className="max-w-md text-h4">{feature.title}</h3>
                <p className="mt-4 max-w-md text-body-base text-ink-muted">{feature.body}</p>
                <ul className="mt-8 flex flex-col items-start gap-2">
                  {feature.links.map((link) => (
                    <li key={link.href}>
                      <Action href={link.href}>{link.label}</Action>
                    </li>
                  ))}
                </ul>
              </div>
              <div className={position % 2 === 0 ? "lg:order-2" : "lg:order-1"}>
                <Panel tone={feature.tone} seed={position} description={feature.description}>
                  {feature.mockup}
                </Panel>
              </div>
            </article>
          ))}
        </div>
      </div>
    </section>
  );
}
