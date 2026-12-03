import type { ComponentProps } from "react";

export const recordingPoster = { source: "/media/poster.jpg", width: 1920, height: 1080 };

export function DemoRecording(properties: ComponentProps<"video">) {
  return (
    <video
      width={recordingPoster.width}
      height={recordingPoster.height}
      muted
      loop
      playsInline
      aria-label="Screen recording of Blossom: press Option Space from any app, pick a request with the arrow keys, open it with return and step back with escape."
      {...properties}
    >
      <source src="/media/demo.mp4" type="video/mp4" />
      <source src="/media/demo.webm" type="video/webm" />
      <track kind="captions" src="/media/demo.vtt" srcLang="en" label="English" />
    </video>
  );
}
