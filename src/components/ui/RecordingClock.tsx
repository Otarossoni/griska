import { useI18n } from "@/i18n/i18n";
import { formatDuration } from "@/lib/format-duration";
import type { ActiveRecording } from "@/lib/use-recorder";
import { useRecordedMs } from "@/lib/use-recorded-ms";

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
  const { t } = useI18n();
  const time = formatDuration(useRecordedMs(recording) / 1000);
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
