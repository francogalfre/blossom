import { useEffect, useState } from "react";
import { usePrefersReducedMotion } from "@/lib/motion";
import { commands } from "./commands";

const characterDelayInMilliseconds = 32;
const lineDelayInMilliseconds = 500;

export function useTyping(shouldType: boolean) {
  const [lineIndex, setLineIndex] = useState(0);
  const [characterCount, setCharacterCount] = useState(0);
  const prefersReducedMotion = usePrefersReducedMotion();
  const finishedLineCount = prefersReducedMotion ? commands.length : lineIndex;
  const isFinished = finishedLineCount === commands.length;

  useEffect(() => {
    if (!shouldType || isFinished) {
      return;
    }

    const isLineTyped = characterCount === commands[lineIndex]?.length;

    function advance() {
      if (isLineTyped) {
        setLineIndex(lineIndex + 1);
        setCharacterCount(0);
        return;
      }

      setCharacterCount(characterCount + 1);
    }

    const timer = window.setTimeout(
      advance,
      isLineTyped ? lineDelayInMilliseconds : characterDelayInMilliseconds,
    );

    return () => window.clearTimeout(timer);
  }, [shouldType, isFinished, lineIndex, characterCount]);

  return { finishedLineCount, characterCount, isFinished };
}
