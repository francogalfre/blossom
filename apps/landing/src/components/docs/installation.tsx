import { Callout } from "fumadocs-ui/components/callout";
import { Step, Steps } from "fumadocs-ui/components/steps";
import { Tab, Tabs } from "fumadocs-ui/components/tabs";
import { Command } from "@/components/ui/command";

export function InstallationGuide() {
  return (
    <div className="not-prose mb-8 flex flex-col gap-6">
      <Callout type="warn" title="First launch on macOS">
        Blossom runs on a Mac with Apple silicon and macOS 14 or later, and it is signed ad hoc
        rather than notarized. macOS therefore blocks the first launch of a copy you downloaded,
        with Homebrew too, and says it cannot check the app for malicious software. Choose Done,
        then open System Settings → Privacy & Security, scroll to Security and click Open Anyway
        beside the line that says Blossom was blocked. Confirm with your password or Touch ID; from
        then on Blossom opens like any app, and updates never ask again.
      </Callout>

      <Tabs items={["Homebrew", "Release ZIP", "From Source"]}>
        <Tab value="Homebrew">
          <div className="flex flex-col gap-3">
            <p className="text-small text-ink-secondary">
              Homebrew adds the tap{" "}
              <code className="font-mono text-ink">galfrevn/homebrew-blossom</code> by itself and
              installs the latest release.
            </p>
            <Command value="brew install galfrevn/blossom/blossom" className="w-full" />
            <p className="text-small text-ink-secondary">
              Homebrew places Blossom in <code className="font-mono text-ink">/Applications</code>.
              Open it from there and allow the first launch.
            </p>
          </div>
        </Tab>

        <Tab value="Release ZIP">
          <div className="flex flex-col gap-3">
            <p className="text-small text-ink-secondary">
              Download <code className="font-mono text-ink">{"Blossom-<version>.zip"}</code> from
              GitHub Releases and open it: Finder unpacks{" "}
              <code className="font-mono text-ink">Blossom.app</code>.
            </p>
            <p className="text-small text-ink-secondary">
              Move <code className="font-mono text-ink">Blossom.app</code> into{" "}
              <code className="font-mono text-ink">/Applications</code> before you open it. A copy
              opened from Downloads runs from a read-only copy macOS makes of a downloaded app and
              cannot update itself.
            </p>
            <p className="text-small text-ink-secondary">
              Launch it and allow the first launch as above.
            </p>
          </div>
        </Tab>

        <Tab value="From Source">
          <div className="flex flex-col gap-3">
            <p className="text-small text-ink-secondary">
              A build from source needs the pinned Rust toolchain and Xcode;{" "}
              <code className="font-mono text-ink">bun run bootstrap</code> installs both.
            </p>
            <Command value="bun install && bun run bootstrap && bun run dev" className="w-full" />
            <p className="text-small text-ink-secondary">
              It runs as <span className="text-ink">Blossom Development</span>, with a bundle
              identifier, a data folder and a Keychain service of its own, so it lives next to an
              installed Blossom, needs no approval and never updates itself.
            </p>
          </div>
        </Tab>
      </Tabs>

      <Steps>
        <Step>
          <h3 className="text-body font-medium text-ink">Install Blossom</h3>
          <p className="mt-1.5 pb-6 text-small text-ink-secondary">
            Run the Homebrew command, or unpack the release archive into{" "}
            <code className="font-mono text-ink">/Applications</code>.
          </p>
        </Step>
        <Step>
          <h3 className="text-body font-medium text-ink">Allow first launch</h3>
          <p className="mt-1.5 pb-6 text-small text-ink-secondary">
            macOS asks once: System Settings → Privacy & Security → Open Anyway.
          </p>
        </Step>
        <Step>
          <h3 className="text-body font-medium text-ink">Connect your agents on first run</h3>
          <p className="mt-1.5 text-small text-ink-secondary">
            Blossom introduces itself from the notch in three steps. Pick the agents you already run
            and it merges its hooks into their configuration, after your own.
          </p>
        </Step>
      </Steps>
    </div>
  );
}
