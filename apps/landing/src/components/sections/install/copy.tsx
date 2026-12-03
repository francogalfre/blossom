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
      className="h-8 shrink-0 rounded-md bg-action px-3 text-button-small transition-colors hover:bg-action-strong"
    >
      <span aria-live="polite">{hasCopied ? "Copied" : "Copy"}</span>
    </button>
  );
}
