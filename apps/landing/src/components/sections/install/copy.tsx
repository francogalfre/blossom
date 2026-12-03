"use client";

import { useEffect, useState } from "react";

const feedbackDurationInMilliseconds = 2000;

type CopyButtonProps = {
  text: string;
};

export function CopyButton({ text }: CopyButtonProps) {
  const [hasCopied, setHasCopied] = useState(false);

  useEffect(() => {
    if (!hasCopied) {
      return;
    }

    const timer = window.setTimeout(() => setHasCopied(false), feedbackDurationInMilliseconds);

    return () => window.clearTimeout(timer);
  }, [hasCopied]);

  async function copy() {
    await navigator.clipboard.writeText(text);
    setHasCopied(true);
  }

  return (
    <button
      type="button"
      onClick={copy}
      className="relative h-8 shrink-0 rounded-full bg-surface px-4 text-button-small text-ink transition duration-200 ease-out hover:-translate-y-px active:translate-y-0 active:scale-97 after:absolute after:-inset-1.5 hover:opacity-70"
    >
      <span aria-live="polite">{hasCopied ? "Copied" : "Copy"}</span>
    </button>
  );
}
