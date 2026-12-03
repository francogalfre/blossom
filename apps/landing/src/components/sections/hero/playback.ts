import { useEffect, useState, type RefObject } from "react";
import { usePrefersReducedMotion } from "@/lib/motion";

type DemoPlaybackInput = {
  video: RefObject<HTMLVideoElement | null>;
  isCovered: boolean;
};

export function useDemoPlayback({ video, isCovered }: DemoPlaybackInput) {
  const prefersReducedMotion = usePrefersReducedMotion();
  const [isVisible, setIsVisible] = useState(false);
  const [requestedPlayback, setRequestedPlayback] = useState<boolean | null>(null);
  const shouldPlay = requestedPlayback ?? !prefersReducedMotion;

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
  }, [video]);

  useEffect(() => {
    const element = video.current;

    if (element === null) {
      return;
    }

    if (!isVisible || !shouldPlay || isCovered) {
      element.pause();
      return;
    }

    element.play().catch((error: unknown) => {
      if (error instanceof DOMException && error.name === "NotAllowedError") {
        setRequestedPlayback(false);
      }
    });
  }, [video, isVisible, shouldPlay, isCovered]);

  return { prefersReducedMotion, requestPlayback: setRequestedPlayback };
}
