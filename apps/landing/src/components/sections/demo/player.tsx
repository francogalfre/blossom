"use client";

import { useEffect, useRef, useState } from "react";

export function DemoPlayer() {
  const video = useRef<HTMLVideoElement>(null);
  const [isPlaying, setIsPlaying] = useState(false);
  const [isVisible, setIsVisible] = useState(false);
  const [isPausedByUser, setIsPausedByUser] = useState(false);
  const [prefersReducedMotion, setPrefersReducedMotion] = useState(true);

  useEffect(() => {
    const query = window.matchMedia("(prefers-reduced-motion: reduce)");
    setPrefersReducedMotion(query.matches);
    setIsPausedByUser(query.matches);
    const update = () => setPrefersReducedMotion(query.matches);
    query.addEventListener("change", update);
    return () => query.removeEventListener("change", update);
  }, []);

  useEffect(() => {
    const element = video.current;
    if (element === null) {
      return;
    }
    const observer = new IntersectionObserver(([entry]) =>
      setIsVisible(entry?.isIntersecting === true),
    );
    observer.observe(element);
    return () => observer.disconnect();
  }, []);

  useEffect(() => {
    const element = video.current;
    if (element === null) {
      return;
    }
    if (isVisible && !isPausedByUser) {
      element.play().catch(() => setIsPausedByUser(true));
    } else {
      element.pause();
    }
  }, [isVisible, isPausedByUser]);

  return (
    <div className="relative">
      <video
        ref={video}
        width={1920}
        height={1080}
        muted
        loop
        playsInline
        autoPlay={!prefersReducedMotion}
        preload="metadata"
        poster="/media/poster.jpg"
        aria-label="Screen recording of Blossom: press Option Space from any app, pick a request with the arrow keys, open it with return and step back with escape."
        onPlay={() => setIsPlaying(true)}
        onPause={() => setIsPlaying(false)}
        className="block h-auto w-full rounded-xl"
      >
        <source src="/media/demo.webm" type="video/webm" />
        <source src="/media/demo.mp4" type="video/mp4" />
      </video>
      <button
        type="button"
        aria-pressed={isPlaying}
        aria-label={isPlaying ? "Pause the demo" : "Play the demo"}
        onClick={() => setIsPausedByUser(isPlaying)}
        className="absolute right-3 bottom-3 grid size-8 place-items-center rounded-full bg-surface/80 text-ink opacity-70 backdrop-blur transition-opacity hover:opacity-100"
      >
        <span
          aria-hidden="true"
          className={
            isPlaying
              ? "h-3 w-3 border-x-4 border-current"
              : "size-0 border-y-[0.4rem] border-l-[0.7rem] border-y-transparent border-l-current"
          }
        />
      </button>
    </div>
  );
}
