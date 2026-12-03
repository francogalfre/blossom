import { Tabs, TabsList, TabsPanel, TabsTab } from "@ui-sdk/react/tabs";
import type { CSSProperties } from "react";
import { Action } from "../_components/action";
import { Checker } from "../_components/checker";
import { Logo } from "../_components/logo";
import { adapters } from "../_data/adapters";
import { documentation, file } from "../_links/repository";

const card = "flex flex-col gap-4 border border-line p-6";

const eyebrow = "font-mono text-eyebrow uppercase";

const fact = "min-h-18 text-h6";

const columns = 2;

const rows = { "--rows": Math.ceil(adapters.length / columns) } as CSSProperties;

export function AgentsSection() {
  return (
    <section id="agents" className="mt-20 border-t border-line lg:mt-40">
      <div className="mx-auto max-w-432">
        <header className="flex flex-wrap items-end justify-between gap-6 px-6 py-10 lg:px-10 lg:py-16">
          <div className="flex max-w-2xl flex-col gap-4">
            <h2 className="text-h3">Bring your own agent.</h2>
            <p className="text-body-large text-ink-muted">
              Blossom includes the adapters below and connects them with a click. Any other agent
              needs an adapter of its own, a small process that speaks JSON-RPC over stdio.
            </p>
          </div>
          <Action href={documentation("architecture/protocol.md")}>Read the protocol</Action>
        </header>
        <Tabs
          defaultValue={adapters[0]?.identifier}
          orientation="vertical"
          className="flex flex-col border-t border-line lg:flex-row"
        >
          <TabsList
            aria-label="Agents and services"
            style={rows}
            className="grid shrink-0 grid-flow-col grid-cols-2 grid-rows-[repeat(var(--rows),auto)] overflow-hidden border-line max-lg:border-b lg:w-120 lg:self-start lg:border-r lg:border-b"
          >
            {adapters.map((adapter) => (
              <TabsTab
                key={adapter.identifier}
                value={adapter.identifier}
                className="relative -mt-px -ml-px flex min-h-14 items-center gap-3 border-t border-l border-line px-4 py-2 text-left text-body-small text-ink-muted transition-colors before:absolute before:inset-y-0 before:left-0 before:w-0.5 hover:text-ink focus-visible:-outline-offset-2 data-selected:bg-surface-secondary data-selected:text-ink data-selected:before:bg-bloom-500 sm:text-h6 lg:px-6"
              >
                <Logo
                  name={adapter.name}
                  logo={adapter.logo}
                  colors={adapter.colors}
                  className="size-6 rounded-md"
                />
                {adapter.name}
              </TabsTab>
            ))}
          </TabsList>
          <div className="grid min-w-0 flex-1">
            {adapters.map((adapter, position) => (
              <TabsPanel
                key={adapter.identifier}
                value={adapter.identifier}
                className="col-start-1 row-start-1 grid gap-4 p-6 transition-opacity duration-200 data-ending-style:opacity-0 data-starting-style:opacity-0 lg:p-10 xl:grid-cols-2"
              >
                <div className="grid gap-4">
                  <div className={card}>
                    <p className={`${eyebrow} text-ink-faint`}>Blossom shows</p>
                    <p className={fact}>{adapter.shows}</p>
                  </div>
                  <div className={card}>
                    <p className={`${eyebrow} text-ink-faint`}>Where it stands</p>
                    <p className={fact}>{adapter.state}</p>
                    <Action href={file(adapter.guide)}>Read its guide</Action>
                  </div>
                </div>
                <div className="relative flex min-h-80 flex-col gap-6 overflow-hidden bg-bloom-700 p-6 text-white lg:p-10">
                  <Checker seed={position + 4} />
                  <div className="relative flex items-center gap-3">
                    <Logo
                      name={adapter.name}
                      logo={adapter.logo}
                      colors={adapter.colors}
                      className="size-12 rounded-xl"
                    />
                    <p className={eyebrow}>You answer from the notch</p>
                  </div>
                  <p className="relative mt-auto text-h4">{adapter.answers}</p>
                </div>
              </TabsPanel>
            ))}
          </div>
        </Tabs>
      </div>
    </section>
  );
}
