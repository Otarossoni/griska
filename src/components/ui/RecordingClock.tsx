import { useEffect, useState } from "react";
import { useI18n } from "@/i18n/i18n";
import { formatDuration } from "@/lib/format-duration";
import type { ActiveRecording } from "@/lib/use-recorder";

type RecordingClockProps = {
  recording: ActiveRecording;
  className?: string;
};

/** Time recorded, without the pauses. */
export function RecordingClock({ recording, className }: RecordingClockProps) {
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
  return (
    <span role="timer" aria-label={t.recordingBar.clock} className={className}>
      {formatDuration((recordedMs + current) / 1000)}
    </span>
  );
}
