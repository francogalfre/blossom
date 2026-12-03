type WaitingProps = {
  title: string;
  detail: string;
};

export function Waiting({ title, detail }: WaitingProps) {
  return (
    <div className="flex h-full flex-col items-center justify-center gap-2 rounded-xl border border-sun-500/50 text-center">
      <span aria-hidden="true" className="mb-1 size-2.5 animate-blink rounded-full bg-sun-500" />
      <p className="text-button-small">{title}</p>
      <p className="text-notch-ink-muted">{detail}</p>
    </div>
  );
}
