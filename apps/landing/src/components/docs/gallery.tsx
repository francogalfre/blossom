import { Tab, Tabs } from "fumadocs-ui/components/tabs";
import { Command } from "@/components/ui/command";
import { ZoomImage } from "./zoom";

const notchCaptures = [
  {
    identifier: "request",
    source: "/docs/request.png",
    alternative: "A permission request waiting in the notch",
    caption: "Request: answer a permission in place, without the keyboard.",
    width: 1000,
    height: 600,
  },
  {
    identifier: "detail",
    source: "/docs/detail.png",
    alternative: "The detail panel of a working session",
    caption: "Detail: the status, steps and output of one session.",
    width: 1000,
    height: 760,
  },
  {
    identifier: "peek",
    source: "/docs/peek.png",
    alternative: "Peek mode listing the sessions of two agents",
    caption: "Peek: every session, opened by resting on the ear.",
    width: 1000,
    height: 560,
  },
  {
    identifier: "command",
    source: "/docs/command.png",
    alternative: "The command bar listing what waits and what it can do",
    caption: "Command: ⌥ Space opens the bar from any app.",
    width: 1100,
    height: 920,
  },
];

export function NotchGallery() {
  return (
    <div className="not-prose mb-8 grid grid-cols-1 gap-4 sm:grid-cols-2">
      {notchCaptures.map((capture) => (
        <figure
          key={capture.identifier}
          className="rounded-card border border-line-subtle bg-card p-3"
        >
          <ZoomImage
            src={capture.source}
            alt={capture.alternative}
            width={capture.width}
            height={capture.height}
            className="h-56 w-full rounded-panel bg-card-raised object-contain"
          />
          <figcaption className="mt-2.5 text-caption text-ink-secondary">
            {capture.caption}
          </figcaption>
        </figure>
      ))}
    </div>
  );
}

export function PluginStarter() {
  return (
    <div className="not-prose mb-8 flex flex-col gap-6">
      <figure className="overflow-hidden rounded-window border border-line bg-card p-3">
        <ZoomImage
          src="/docs/plugins.png"
          alt="The Plugins pane of Blossom settings"
          width={1300}
          height={856}
          className="h-auto w-full rounded-panel"
        />
        <figcaption className="mt-2.5 text-center text-caption text-ink-secondary">
          Plugins pane in Settings: toggle plugins and grant host/file permissions individually.
        </figcaption>
      </figure>

      <Tabs items={["Rust", "AssemblyScript", "JavaScript"]}>
        <Tab value="Rust">
          <div className="flex flex-col gap-3">
            <Command value="bun run plugin weather" className="w-full" />
            <p className="text-small text-ink-secondary">
              Copies the Rust template into{" "}
              <code className="font-mono text-ink">plugins/weather</code> and builds a WebAssembly
              module that runs in the Extism sandbox of Blossom.
            </p>
          </div>
        </Tab>

        <Tab value="AssemblyScript">
          <div className="flex flex-col gap-3">
            <Command value="bun run plugin weather assemblyscript" className="w-full" />
            <p className="text-small text-ink-secondary">
              Writes the AssemblyScript template, which compiles straight to WebAssembly and runs in
              the same Extism sandbox, under the same limits.
            </p>
          </div>
        </Tab>

        <Tab value="JavaScript">
          <div className="flex flex-col gap-3">
            <Command value="bun run plugin weather javascript" className="w-full" />
            <p className="text-small text-ink-secondary">
              Bundles one ES module that Blossom runs in the QuickJS engine it embeds, pinned by
              hash, with the same permissions and limits as a module of WebAssembly.
            </p>
          </div>
        </Tab>
      </Tabs>
    </div>
  );
}
