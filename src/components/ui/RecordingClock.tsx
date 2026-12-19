import { useEffect, useState } from "react";
import { useI18n } from "@/i18n/i18n";
import { formatDuration } from "@/lib/format-duration";
import type { ActiveRecording } from "@/lib/use-recorder";

type RecordingClockProps = {
  recording: Pick<ActiveRecording, "recordedMs" | "sinceMs">;
  /** Read by screen readers. Without it, the clock is of a recording. */
  label?: string;
  /** One unit per line, for a narrow place. */
  isStacked?: boolean;
  className?: string;
};

/** Time recorded, without the pauses. */
export function RecordingClock({
  recording,
  label,
  isStacked = false,
  className,
}: RecordingClockProps) {
  const { recordedMs, sinceMs } = recording;
  const [now, setNow] = useState(Date.now);
  const { t } = useI18n();
  const isPaused = sinceMs === null;

  useEffect(() => {
    if (isPaused) return;
    const interval = setInterval(() => setNow(Date.now()), 250);
    return () => clearInterval(interval);
  }, [isPaused]);

  const current = isPaused ? 0 : Math.max(0, now - sinceMs);
  const time = formatDuration((recordedMs + current) / 1000);
  return (
    <span role="timer" aria-label={label ?? t.recordingBar.clock} className={className}>
      {isStacked
        ? time.split(":").map((unit, index) => (
            <span key={index} className="block text-center">
              {unit.padStart(2, "0")}
            </span>
          ))
        : time}
    </span>
  );
}
