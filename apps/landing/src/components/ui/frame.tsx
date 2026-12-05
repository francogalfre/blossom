import Image from "next/image";
import type { ReactNode } from "react";

const backdrops = {
  sand: "bg-sand",
  stone: "bg-stone",
  clay: "bg-clay",
  sage: "bg-sage",
  paper: "bg-card-raised",
};

type FrameProps = {
  backdrop?: keyof typeof backdrops;
  image?: {
    source: string;
    alt: string;
    priority?: boolean;
  };
  video?: {
    source: string;
    poster?: string;
  };
  className?: string;
  children?: ReactNode;
};

export function Frame({ backdrop = "stone", image, video, className = "", children }: FrameProps) {
  return (
    <div
      className={`relative z-1 grid grid-cols-1 grid-rows-1 overflow-hidden rounded-card after:pointer-events-none after:absolute after:inset-0 after:z-30 after:rounded-card after:border after:border-line-subtle ${backdrops[backdrop]} ${className}`}
    >
      {image ? (
        <div className="relative z-1 col-span-full row-span-full overflow-hidden">
          <Image
            src={image.source}
            alt={image.alt}
            fill
            priority={image.priority ?? false}
            sizes="100vw"
            className="object-cover"
          />
        </div>
      ) : null}
      {video ? (
        <div className="relative z-1 col-span-full row-span-full overflow-hidden">
          <video
            src={video.source}
            {...(video.poster !== undefined ? { poster: video.poster } : {})}
            autoPlay
            muted
            loop
            playsInline
            className="size-full object-cover"
          />
        </div>
      ) : null}
      <div className="relative z-20 col-span-full row-span-full min-h-0">{children}</div>
    </div>
  );
}
