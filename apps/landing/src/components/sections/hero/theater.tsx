import {
  Dialog,
  DialogBackdrop,
  DialogClose,
  DialogContent,
  DialogTitle,
  DialogTrigger,
} from "@ui-sdk/react/dialog";
import { getImageProps } from "next/image";
import type { RefObject } from "react";
import { ExpandIcon } from "./expand";
import { DemoRecording, recordingPoster } from "./recording";

const {
  props: { src: optimizedPoster },
} = getImageProps({
  src: recordingPoster.source,
  alt: "",
  width: recordingPoster.width / 2,
  height: recordingPoster.height / 2,
});

type DemoTheaterProps = {
  preview: RefObject<HTMLVideoElement | null>;
  shouldAutoPlay: boolean;
  onOpenChange: (isOpen: boolean) => void;
};

export function DemoTheater({ preview, shouldAutoPlay, onOpenChange }: DemoTheaterProps) {
  return (
    <Dialog onOpenChange={onOpenChange}>
      <DialogTrigger
        aria-label="Watch the demo larger"
        className="absolute inset-0 flex cursor-zoom-in items-end rounded-2xl p-3 focus-visible:-outline-offset-4 sm:rounded-4xl sm:p-5"
      >
        <span
          aria-hidden="true"
          className="grid size-8 place-items-center rounded-full bg-surface/90 text-ink"
        >
          <ExpandIcon />
        </span>
      </DialogTrigger>

      <DialogBackdrop className="fixed inset-0 bg-black/85 transition-opacity duration-300 data-ending-style:opacity-0 data-starting-style:opacity-0" />

      <DialogContent className="inset-0 m-auto h-fit max-h-none w-[min(calc(100vw-1.5rem),calc((100dvh-6rem)*16/9))] max-w-none flex-col items-end gap-3 overflow-visible border-0 bg-transparent p-0 transition-[opacity,scale] duration-300 backdrop:bg-transparent open:flex data-ending-style:scale-95 data-ending-style:opacity-0 data-starting-style:scale-95 data-starting-style:opacity-0">
        <DialogTitle className="sr-only">Blossom demo</DialogTitle>

        <DialogClose className="h-11 rounded-full bg-white px-5 text-button-small text-black hover:opacity-85 focus-visible:outline-white">
          Close
        </DialogClose>

        <DemoRecording
          controls
          poster={optimizedPoster}
          autoPlay={shouldAutoPlay}
          onLoadedMetadata={(event) => {
            event.currentTarget.currentTime = preview.current?.currentTime ?? 0;
          }}
          className="block aspect-video h-auto w-full rounded-xl bg-black"
        />
      </DialogContent>
    </Dialog>
  );
}
