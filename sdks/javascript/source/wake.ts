import type { Alert, Awakening } from "../generated/contract";

export function waking(wake: () => Alert | null): () => string {
  return () => {
    const alert = wake();
    const awakening: Awakening = alert === null ? {} : { alert };
    return JSON.stringify(awakening);
  };
}
