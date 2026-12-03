import { Reveal } from "@/components/ui/reveal";
import { AttentionDemo } from "./attention";
import { FeatureCard } from "./card";
import { CommandDemo } from "./command";
import { PipelinesDemo } from "./pipelines";
import { PluginsDemo } from "./plugins";
import { RequestsDemo } from "./requests";
import { SessionsDemo } from "./sessions";

export function FeaturesSection() {
  return (
    <section id="features" className="py-16 sm:py-24 lg:py-40">
      <div className="mx-auto w-full max-w-5xl px-4 sm:px-6">
        <Reveal className="flex flex-col gap-6 px-2 sm:px-0 md:flex-row md:items-end md:justify-between">
          <h2 className="max-w-md text-h3">Everything that needs you, in one place.</h2>
          <p className="max-w-xs text-body-base text-ink-muted">
            Requests, sessions, pipelines, plugins and a command bar, all in the notch. Nothing else
            asks for your attention.
          </p>
        </Reveal>
        <div className="mt-10 grid grid-cols-1 gap-4 sm:mt-16 md:grid-cols-2 lg:gap-6">
          <FeatureCard
            identifier="requests"
            size="short"
            title="Answer from the notch"
            body="See the diff, command or plan, click Allow and keep typing."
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
            identifier="sessions"
            size="short"
            title="Every session at a glance"
            body="Grouped by agent or project, with plan limits and a way to its terminal."
            tone="sun"
            seed={5}
            delay={0}
          >
            <SessionsDemo />
          </FeatureCard>
          <FeatureCard
            identifier="attention"
            size="short"
            title="One list of what needs you"
            body="When two or more things wait, they gather in one list, in order."
            tone="rose"
            seed={6}
            delay={0.08}
          >
            <AttentionDemo />
          </FeatureCard>
          <FeatureCard
            identifier="plugins"
            size="tall"
            title="Plugins, sandboxed"
            body="Sandboxed, with alerts of their own. Network and files stay off until you say."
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
