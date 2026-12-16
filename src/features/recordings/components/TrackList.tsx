import { Volume1, VolumeX } from "lucide-react";
import { useMemo } from "react";
import { DeviceIcon } from "@/components/ui/DeviceIcon";
import { Waveform } from "@/components/ui/Waveform";
import { audioSourceLabels } from "@/lib/audio-source-labels";
import { cn } from "@/lib/cn";
import type { Recording } from "@/lib/recording";
import type { RecordingPlayer } from "@/lib/use-player";
import type { useWaveforms } from "@/lib/use-waveforms";
import { VolumeSlider } from "./VolumeSlider";

const trackColors = { microphone: "text-primary", system: "text-system" };

/** Half of the bars, because this drawing is narrow. */
function halve(levels: number[]): number[] {
  return levels
    .filter((_, bar) => bar % 2 === 0)
    .map((level, pair) => Math.max(level, levels[pair * 2 + 1] ?? 0));
}

type TrackListProps = {
  tracks: Recording["tracks"];
  player: RecordingPlayer;
  waveforms: ReturnType<typeof useWaveforms>;
  isLocked: boolean;
};

export function TrackList({ tracks, player, waveforms, isLocked }: TrackListProps) {
  const levels = useMemo(
    () => ({
      microphone: halve(waveforms?.microphone ?? []),
      system: halve(waveforms?.system ?? []),
    }),
    [waveforms],
  );

  return (
    <section
      aria-labelledby="tracks-title"
      className="min-w-0 shrink grow-999 basis-135 rounded-xl border border-line bg-surface-translucent px-4.5 pt-4 pb-1.5"
    >
      <div className="mb-1.5 flex items-baseline justify-between">
        <h2 id="tracks-title" className="text-lg font-bold">
          Fontes de áudio
        </h2>
        <span className="text-xs text-subtle">
          {tracks.length > 1 ? "Faixas armazenadas separadamente" : "Gravada em faixa única"}
        </span>
      </div>
      {tracks.map(({ kind, deviceName }) => {
        const { name } = audioSourceLabels[kind];
        const isMuted = player.muted.includes(kind);
        const volume = player.trackVolumes[kind] ?? 1;
        const muteLabel = `${isMuted ? "Ativar" : "Silenciar"} ${name.toLowerCase()}`;
        const MuteIcon = isMuted ? VolumeX : Volume1;
        return (
          <div key={kind} className="flex items-center gap-3 border-t border-line-subtle py-3">
            <div
              className={cn(
                "grid size-8.5 shrink-0 place-items-center rounded-lg border border-line-strong",
                trackColors[kind],
              )}
            >
              <DeviceIcon kind={kind} />
            </div>
            <div className="flex w-42.5 min-w-0 flex-col gap-0.5">
              <span className="text-base font-semibold">{name}</span>
              <span title={deviceName} className="truncate text-xs text-subtle">
                {deviceName}
              </span>
            </div>
            <Waveform
              levels={levels[kind]}
              strokeWidth={2}
              className={cn(
                "h-7 min-w-20 flex-1",
                trackColors[kind],
                isMuted ? "opacity-20" : "opacity-75",
              )}
            />
            <button
              type="button"
              aria-pressed={isMuted}
              aria-label={muteLabel}
              title={muteLabel}
              disabled={isLocked}
              onClick={() => player.toggleMuted(kind)}
              className={cn(
                "grid size-8 shrink-0 place-items-center rounded-md border transition-colors duration-120 disabled:pointer-events-none disabled:opacity-50",
                isMuted
                  ? "border-record/45 bg-record/10 text-record-soft"
                  : "border-line-control text-soft hover:border-line-control-hover hover:bg-surface-hover",
              )}
            >
              <MuteIcon size={15} strokeWidth={1.75} aria-hidden="true" />
            </button>
            <VolumeSlider
              label={`Volume: ${name}`}
              value={volume}
              disabled={isMuted || isLocked}
              onChange={(next) => player.setTrackVolume(kind, next)}
              className="w-24"
            />
            <span className="w-8.5 shrink-0 text-xs text-muted tabular-nums">
              {Math.round(volume * 100)}%
            </span>
          </div>
        );
      })}
    </section>
  );
}
