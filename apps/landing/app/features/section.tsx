import type { ReactNode } from "react";
import { Action } from "../_components/action";
import { documentation, file } from "../_links/repository";
import { CommandMockup } from "./_components/command";
import { FeatureIndex } from "./_components/index";
import { Panel, type PanelTone } from "./_components/panel";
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
    body: "The agents that run sit as tiles next to the notch, with a badge for the most urgent state. A permission request or a question opens its panel without taking the keyboard: answer with a click, or with a key once the pointer has been there.",
    tone: "bloom",
    description:
      "A permission request in the notch: Borealis asks to run the test suite, with Reject and Allow, and a second agent waiting.",
    mockup: <RequestMockup />,
    links: [{ label: "See the agents", href: "#agents" }],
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
    body: "A plugin is a WebAssembly module in a sandbox. It adds an indicator, commands to the command bar and a panel of its own. It reaches the network or your files only once you turn that on in settings.",
    tone: "mint",
    description:
      "Three plugins with their switches: Releases and Status are on with the hosts they may reach, and Tally is off.",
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
