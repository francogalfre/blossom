"use client";

import Image from "next/image";
import { useRef, useState } from "react";
import { useDemoPlayback } from "./playback";
import { DemoRecording, recordingPoster } from "./recording";
import { DemoTheater } from "./theater";
import { PlaybackToggle } from "./toggle";

export function DemoPlayer() {
  const video = useRef<HTMLVideoElement>(null);
  const [hasStarted, setHasStarted] = useState(false);
  const [isPlaying, setIsPlaying] = useState(false);
  const [isExpanded, setIsExpanded] = useState(false);
  const { prefersReducedMotion, requestPlayback } = useDemoPlayback({
    video,
    isCovered: isExpanded,
  });

  return (
    <div className="relative">
      <Image
        src={recordingPoster.source}
        alt=""
        width={recordingPoster.width}
        height={recordingPoster.height}
        sizes="(min-width: 64rem) 61rem, calc(100vw - 3rem)"
        loading="eager"
        fetchPriority="high"
        className="block h-auto w-full rounded-xl"
      />

      <DemoRecording
        ref={video}
        preload="none"
        onPlaying={() => setHasStarted(true)}
        onPlay={() => setIsPlaying(true)}
        onPause={() => setIsPlaying(false)}
        className={`absolute inset-0 size-full rounded-xl ${hasStarted ? "" : "opacity-0"}`}
      />

      <DemoTheater
        preview={video}
        shouldAutoPlay={!prefersReducedMotion}
        onOpenChange={setIsExpanded}
      />

      <PlaybackToggle isPlaying={isPlaying} onToggle={() => requestPlayback(!isPlaying)} />
    </div>
  );
}
