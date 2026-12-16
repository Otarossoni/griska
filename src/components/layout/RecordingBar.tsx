import { Square } from "lucide-react";
import { useEffect, useState } from "react";
import { Button } from "@/components/ui/Button";
import { DeviceIcon } from "@/components/ui/DeviceIcon";
import { audioSourceLabels } from "@/lib/audio-source-labels";
import { formatDuration } from "@/lib/format-duration";
import type { AudioSources } from "@/lib/use-audio-sources";
import type { RecorderState, SourceStatus } from "@/lib/use-recorder";
import { useTauriEvent } from "@/lib/use-tauri-event";

type Levels = Record<keyof AudioSources, number | null>;

const SILENCE_DB = -60;

/** Loudness is perceived in decibels, so a linear bar would barely move with speech. */
function toPercent(peak: number): number {
  const decibels = 20 * Math.log10(Math.max(peak, 1e-6));
  return Math.max(0, Math.min(100, (1 - decibels / SILENCE_DB) * 100));
}

function ElapsedTime({ since }: { since: number }) {
  const [now, setNow] = useState(Date.now);

  useEffect(() => {
    const interval = setInterval(() => setNow(Date.now()), 250);
    return () => clearInterval(interval);
  }, []);

  return (
    <span role="timer" aria-label="Tempo de gravação" className="text-lg font-semibold tabular-nums">
      {formatDuration(Math.max(0, now - since) / 1000)}
    </span>
  );
}

/** Keeps the levels to itself, because they change 10 times per second. */
function SourceLevels({ sources }: { sources: SourceStatus[] }) {
  const [levels, setLevels] = useState<Levels>();
  useTauriEvent<Levels>("recorder-levels", setLevels);

  return sources.map(({ kind, deviceName, isLost }) => (
    <div key={kind} className="flex min-w-0 flex-1 items-center gap-2.5 text-soft">
      <DeviceIcon kind={kind} />
      <div className="flex min-w-0 flex-1 flex-col gap-1.25">
        <span title={deviceName} className="truncate text-xs text-muted">
          {audioSourceLabels[kind].name} · {deviceName}
        </span>
        {isLost ? (
          <span className="text-xs text-warning">Desconectado</span>
        ) : (
          <span aria-hidden="true" className="h-1 overflow-hidden rounded-xs bg-meter-off">
            <span
              className="block h-full bg-primary transition-[width] duration-100"
              style={{ width: `${toPercent(levels?.[kind] ?? 0)}%` }}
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

/** Recording in progress, visible on every screen. */
export function RecordingBar({ recording, isStopping, onStop }: RecordingBarProps) {
  return (
    <section
      aria-label="Gravação em andamento"
      className="flex h-14 shrink-0 items-center gap-6 border-b border-line-subtle bg-surface px-5.5"
    >
      <div className="flex items-center gap-2.5">
        <span className="size-2.5 animate-record rounded-full bg-record" />
        <ElapsedTime since={recording.startedAtMs} />
      </div>
      <SourceLevels sources={recording.sources} />
      <Button onClick={onStop} disabled={isStopping}>
        <Square size={11} fill="currentColor" aria-hidden="true" className="text-record" />
        {isStopping ? "Salvando…" : "Parar"}
      </Button>
    </section>
  );
}
