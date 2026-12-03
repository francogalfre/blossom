import { useEffect, useState } from "react";

type ClockProps = {
  isRunning: boolean;
};

export function Clock({ isRunning }: ClockProps) {
  const [seconds, setSeconds] = useState(0);

  useEffect(() => {
    if (!isRunning) {
      return;
    }

    const timer = setInterval(() => setSeconds((current) => current + 1), 1000);

    return () => clearInterval(timer);
  }, [isRunning]);

  return (
    <span className="text-eyebrow text-notch-ink-muted tabular-nums">
      {Math.floor(seconds / 60)}:{String(seconds % 60).padStart(2, "0")}
    </span>
  );
}
