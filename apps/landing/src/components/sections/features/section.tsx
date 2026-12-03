import { Reveal } from "@/components/ui/reveal";
import { FeatureCard } from "./card";
import { CommandDemo } from "./command";
import { PipelinesDemo } from "./pipelines";
import { PluginsDemo } from "./plugins";
import { RequestsDemo } from "./requests";

export function FeaturesSection() {
  return (
    <section id="features" className="py-16 sm:py-24 lg:py-40">
      <div className="mx-auto w-full max-w-5xl px-4 sm:px-6">
        <Reveal className="flex flex-col gap-6 px-2 sm:px-0 md:flex-row md:items-end md:justify-between">
          <h2 className="max-w-md text-h3">Everything that needs you, in one place.</h2>
          <p className="max-w-xs text-body-base text-ink-muted">
            Requests, pipelines, plugins and a command bar, all in the notch. Nothing else asks for
            your attention.
          </p>
        </Reveal>
        <div className="mt-10 grid grid-cols-1 gap-4 sm:mt-16 md:grid-cols-2 lg:gap-6">
          <FeatureCard
            identifier="requests"
            size="short"
            title="Answer from the notch"
            body="A request opens without taking your keyboard. Click Allow and keep typing."
            tone="bloom"
            seed={1}
            delay={0}
          >
            <RequestsDemo />
          </FeatureCard>
          <FeatureCard
            identifier="pipelines"
            size="short"
            title="Watch your pipelines"
            body="GitHub Actions runs sit next to your agents, with a toast when one ends."
            tone="sky"
            seed={2}
            delay={0.08}
          >
            <PipelinesDemo />
          </FeatureCard>
          <FeatureCard
            identifier="plugins"
            size="tall"
            title="Plugins, sandboxed"
            body="Every plugin runs in a sandbox. Network and files stay off until you say."
            tone="mint"
            seed={3}
            delay={0}
          >
            <PluginsDemo />
          </FeatureCard>
          <FeatureCard
            identifier="keyboard"
            size="tall"
            title="One shortcut, everything"
            body="Press ⌥ Space in any app to search requests, sessions and plugin commands."
            tone="violet"
            seed={4}
            delay={0.08}
          >
            <CommandDemo />
          </FeatureCard>
        </div>
      </div>
    </section>
  );
}
