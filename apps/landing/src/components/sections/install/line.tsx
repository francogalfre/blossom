type TerminalLineProps = {
  text: string;
  isTyping: boolean;
};

export function TerminalLine({ text, isTyping }: TerminalLineProps) {
  return (
    <div className="flex flex-col gap-1">
      <p className="wrap-anywhere">
        <span className="text-notch-ink-muted">$ </span>
        {text}
        {isTyping ? (
          <span
            aria-hidden="true"
            className="ml-0.5 inline-block h-4 w-2 animate-blink bg-notch-ink align-middle"
          />
        ) : null}
      </p>
      {isTyping ? null : <p className="text-notch-ink-muted">✓ done</p>}
    </div>
  );
}
