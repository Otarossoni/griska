import { Pause, Play, Square } from "lucide-react";
import { useState } from "react";
import { Button } from "@/components/ui/Button";
import { DeviceIcon } from "@/components/ui/DeviceIcon";
import { MuteButton } from "@/components/ui/MuteButton";
import { RecordingClock } from "@/components/ui/RecordingClock";
import { useI18n } from "@/i18n/i18n";
import { toLoudness } from "@/lib/loudness";
import { cn } from "@/lib/cn";
import type { ActiveRecording, Recorder, SourcePeaks } from "@/lib/use-recorder";
import { useTauriEvent } from "@/lib/use-tauri-event";

type SourceLevelsProps = { recording: ActiveRecording; recorder: Recorder };

/** Keeps the levels to itself, because they change 10 times per second. */
function SourceLevels({ recording, recorder }: SourceLevelsProps) {
  const { sources, sinceMs } = recording;
  const [levels, setLevels] = useState<SourcePeaks>();
  useTauriEvent<SourcePeaks>("recorder-levels", setLevels);
  const { t } = useI18n();

  return sources.map((source) => {
    const { kind, deviceName, isLost, isMuted } = source;
    return (
      <div key={kind} className="flex min-w-0 flex-1 items-center gap-2.5 text-soft">
        {isLost ? (
          <DeviceIcon kind={kind} />
        ) : (
          <MuteButton
            source={source}
            onChange={(muted) => recorder.setMuted(kind, muted)}
            isDisabled={recorder.isEnding}
          />
        )}
        <div className="flex min-w-0 flex-1 flex-col gap-1.25">
          <span title={deviceName} className="truncate text-xs text-muted">
            {t.audioSources[kind].name} · {deviceName}
          </span>
          {isLost ? (
            <span className="text-xs text-warning">{t.common.disconnected}</span>
          ) : isMuted ? (
            <span className="text-xs text-warning">{t.common.off}</span>
          ) : (
            <span aria-hidden="true" className="h-1 overflow-hidden rounded-xs bg-meter-off">
              <span
                className="block h-full bg-primary transition-[width] duration-100"
                style={{ width: `${sinceMs === null ? 0 : toLoudness(levels?.[kind] ?? 0) * 100}%` }}
              />
            </span>
          )}
        </div>
      </div>
    );
  });
}

type RecordingBarProps = {
  recording: ActiveRecording;
  recorder: Recorder;
};

/** Recording in progress, for the screens other than the home, which shows it by itself. */
export function RecordingBar({ recording, recorder }: RecordingBarProps) {
  const { isStopping, isEnding, pause, resume, stop } = recorder;
  const { t } = useI18n();
  const isPaused = recording.sinceMs === null;
  const PauseIcon = isPaused ? Play : Pause;
  return (
    <section
      aria-label={t.recordingBar.label}
      className="flex h-14 shrink-0 items-center gap-6 border-b border-line-subtle bg-surface px-5.5"
    >
      <div className="flex items-center gap-2.5">
        <span
          aria-hidden="true"
          className={cn("size-2.5 rounded-full", isPaused ? "bg-warning" : "animate-record bg-record")}
        />
        <RecordingClock
          recording={recording}
          className="text-lg font-semibold tabular-nums"
        />
        {isPaused && <span className="text-sm text-warning">{t.recordingBar.paused}</span>}
      </div>
      <SourceLevels recording={recording} recorder={recorder} />
      <div className="flex gap-2">
        <Button onClick={isPaused ? resume : pause} disabled={isEnding}>
          <PauseIcon size={13} fill="currentColor" aria-hidden="true" />
          {isPaused ? t.recordingBar.resume : t.recordingBar.pause}
        </Button>
        <Button onClick={stop} disabled={isEnding}>
          <Square size={11} fill="currentColor" aria-hidden="true" className="text-record" />
          {isStopping ? t.common.saving : t.recordingBar.stop}
        </Button>
      </div>
    </section>
  );
}
