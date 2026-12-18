import { Square } from "lucide-react";
import { useState } from "react";
import { Button } from "@/components/ui/Button";
import { DeviceIcon } from "@/components/ui/DeviceIcon";
import { RecordingClock } from "@/components/ui/RecordingClock";
import { useI18n } from "@/i18n/i18n";
import { toLoudness } from "@/lib/loudness";
import type { RecorderState, SourcePeaks, SourceStatus } from "@/lib/use-recorder";
import { useTauriEvent } from "@/lib/use-tauri-event";

/** Keeps the levels to itself, because they change 10 times per second. */
function SourceLevels({ sources }: { sources: SourceStatus[] }) {
  const [levels, setLevels] = useState<SourcePeaks>();
  useTauriEvent<SourcePeaks>("recorder-levels", setLevels);
  const { t } = useI18n();

  return sources.map(({ kind, deviceName, isLost }) => (
    <div key={kind} className="flex min-w-0 flex-1 items-center gap-2.5 text-soft">
      <DeviceIcon kind={kind} />
      <div className="flex min-w-0 flex-1 flex-col gap-1.25">
        <span title={deviceName} className="truncate text-xs text-muted">
          {t.audioSources[kind].name} · {deviceName}
        </span>
        {isLost ? (
          <span className="text-xs text-warning">{t.common.disconnected}</span>
        ) : (
          <span aria-hidden="true" className="h-1 overflow-hidden rounded-xs bg-meter-off">
            <span
              className="block h-full bg-primary transition-[width] duration-100"
              style={{ width: `${toLoudness(levels?.[kind] ?? 0) * 100}%` }}
            />
          </span>
        )}
      </div>
    </div>
  ));
}

type RecordingBarProps = {
  recording: Extract<RecorderState, { status: "recording" }>;
  isStopping: boolean;
  onStop: () => void;
};

/** Recording in progress, for the screens other than the home, which shows it by itself. */
export function RecordingBar({ recording, isStopping, onStop }: RecordingBarProps) {
  const { t } = useI18n();
  return (
    <section
      aria-label={t.recordingBar.label}
      className="flex h-14 shrink-0 items-center gap-6 border-b border-line-subtle bg-surface px-5.5"
    >
      <div className="flex items-center gap-2.5">
        <span className="size-2.5 animate-record rounded-full bg-record" />
        <RecordingClock
          since={recording.startedAtMs}
          className="text-lg font-semibold tabular-nums"
        />
      </div>
      <SourceLevels sources={recording.sources} />
      <Button onClick={onStop} disabled={isStopping}>
        <Square size={11} fill="currentColor" aria-hidden="true" className="text-record" />
        {isStopping ? t.common.saving : t.recordingBar.stop}
      </Button>
    </section>
  );
}
