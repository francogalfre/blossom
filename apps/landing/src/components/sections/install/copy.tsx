"use client";

import { useEffect, useState } from "react";

const feedbackDuration = 2000;

export function CopyButton({ text }: { text: string }) {
  const [hasCopied, setHasCopied] = useState(false);

  useEffect(() => {
    if (!hasCopied) {
      return;
    }
    const timer = window.setTimeout(() => setHasCopied(false), feedbackDuration);
    return () => window.clearTimeout(timer);
  }, [hasCopied]);

  return (
    <button
      type="button"
      onClick={async () => {
        await navigator.clipboard.writeText(text);
        setHasCopied(true);
      }}
      className="h-8 shrink-0 rounded-full bg-surface px-4 text-button-small text-ink transition duration-200 ease-out hover:-translate-y-px active:translate-y-0 active:scale-97 hover:opacity-70"
    >
      <span aria-live="polite">{hasCopied ? "Copied" : "Copy"}</span>
    </button>
  );
}
