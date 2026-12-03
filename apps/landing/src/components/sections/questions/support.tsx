import { Checker } from "@/components/ui/checker";
import { Reveal } from "@/components/ui/reveal";
import { repository } from "@/lib/links";

export function SupportCard() {
  return (
    <Reveal from="grow" className="grid">
      <div className="relative isolate flex flex-col items-start justify-end gap-5 overflow-hidden rounded-3xl bg-bloom-100 p-6 pt-16 sm:p-8 sm:pt-20 lg:min-h-80 text-steel-950">
        <div aria-hidden="true" className="absolute inset-0 -z-10 mask-b-from-30% mask-b-to-80%">
          <Checker seed={4} pattern="blocks" />
        </div>
        <div className="flex flex-col gap-2">
          <p className="text-h4">Still stuck?</p>
          <p className="text-body-base text-steel-700">Open an issue and ask in the open.</p>
        </div>
        <a
          href={`${repository}/issues`}
          className="inline-flex h-11 items-center rounded-full bg-steel-950 px-5 text-button-small text-white transition duration-200 ease-out hover:-translate-y-px hover:bg-bloom-700 active:translate-y-0 active:scale-97"
        >
          Ask on GitHub
        </a>
      </div>
    </Reveal>
  );
}
