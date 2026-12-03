import { useEffect } from "react";
import type { Position } from "./list";

const positionsOfKeys: Readonly<Record<string, Position>> = { a: 0, d: 1 };

type ShortcutsInput = {
  isActive: boolean;
  onAnswer: (position: Position) => void;
};

export function useAnswerShortcuts({ isActive, onAnswer }: ShortcutsInput) {
  useEffect(() => {
    if (!isActive) {
      return;
    }

    function answerWithKey(event: KeyboardEvent) {
      if (event.metaKey || event.ctrlKey || event.altKey) {
        return;
      }

      const position = positionsOfKeys[event.key.toLowerCase()];

      if (position !== undefined) {
        onAnswer(position);
      }
    }

    window.addEventListener("keydown", answerWithKey);

    return () => window.removeEventListener("keydown", answerWithKey);
  }, [isActive, onAnswer]);
}
