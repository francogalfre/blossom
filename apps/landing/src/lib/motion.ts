import { useSyncExternalStore } from "react";

const reducedMotionQuery = "(prefers-reduced-motion: reduce)";

function subscribe(onChange: () => void): () => void {
  const query = window.matchMedia(reducedMotionQuery);
  query.addEventListener("change", onChange);

  return () => query.removeEventListener("change", onChange);
}

function readPreference(): boolean {
  return window.matchMedia(reducedMotionQuery).matches;
}

function readServerPreference(): boolean {
  return false;
}

export function usePrefersReducedMotion(): boolean {
  return useSyncExternalStore(subscribe, readPreference, readServerPreference);
}
