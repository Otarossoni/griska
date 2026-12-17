import { useEffect, useState } from "react";
import { formatDuration } from "@/lib/format-duration";

type RecordingClockProps = {
  /** Unix time in milliseconds. */
  since: number;
  className?: string;
};

export function RecordingClock({ since, className }: RecordingClockProps) {
  const [now, setNow] = useState(Date.now);

  useEffect(() => {
    const interval = setInterval(() => setNow(Date.now()), 250);
    return () => clearInterval(interval);
  }, []);

  return (
    <span role="timer" aria-label="Tempo de gravação" className={className}>
      {formatDuration(Math.max(0, now - since) / 1000)}
    </span>
  );
}
