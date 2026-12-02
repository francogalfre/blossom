import type { Refusal } from "../generated/contract";

interface Host {
  fetch(request: string): string;
  read(request: string): string;
  list(request: string): string;
  now(): string;
  settings(): string;
  alarm(request: string): string;
  recall(): string;
  remember(request: string): string;
}

declare global {
  const blossom: Host;
}

export type Reply<Answer> = { answered: Answer } | { refused: Refusal };

export function asked<Answer>(call: () => string): Reply<Answer> {
  return JSON.parse(call()) as Reply<Answer>;
}

export function sent(request: unknown): string {
  return JSON.stringify(request);
}

export function mapped<Answer, Mapped>(
  reply: Reply<Answer>,
  map: (answer: Answer) => Mapped,
): Reply<Mapped> {
  return "answered" in reply ? { answered: map(reply.answered) } : reply;
}
