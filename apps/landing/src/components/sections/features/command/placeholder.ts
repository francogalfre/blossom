import { useEffect, useState } from "react";

const typedWord = "test";
const typingCycleLength = 10;
const typingIntervalInMilliseconds = 350;

export function useTypedPlaceholder(shouldType: boolean): string {
  const [typedLength, setTypedLength] = useState(0);

  useEffect(() => {
    if (!shouldType) {
      return;
    }

    const timer = setInterval(
      () => setTypedLength((current) => (current + 1) % typingCycleLength),
      typingIntervalInMilliseconds,
    );

    return () => clearInterval(timer);
  }, [shouldType]);

  if (!shouldType || typedLength === 0) {
    return "Search";
  }

  return typedWord.slice(0, typedLength);
}
