import { Pause, Play, VolumeX } from "lucide-react";
import { useState } from "react";
import { Button } from "@/components/ui/Button";
import { DeviceIcon } from "@/components/ui/DeviceIcon";
import { Waveform } from "@/components/ui/Waveform";
import { audioSourceLabels } from "@/lib/audio-source-labels";
import { formatDuration } from "@/lib/format-duration";
import { recordingTone, type Recording } from "@/lib/recording";
import { usePlayer } from "@/lib/use-player";

type PlayerProps = {
  recording: Recording;
  /** While recording, playing would put this audio in the new recording. */
  isLocked: boolean;
  onError: (message: string) => void;
};

export function Player({ recording, isLocked, onError }: PlayerProps) {
  const player = usePlayer(recording.id, onError);
  /** Position under the pointer. The audio only jumps when it is released. */
  const [dragged, setDragged] = useState<number>();
  const position = dragged ?? player.positionSeconds;

  function commitSeek() {
    if (dragged === undefined) return;
    player.seek(dragged);
    setDragged(undefined);
  }

  return (
    <section
      aria-label="Reprodução"
      data-tone={recordingTone(recording.id)}
      className="flex flex-col gap-4 rounded-xl border border-line bg-surface-translucent p-5"
    >
      <Waveform levels={recording.waveform} className="h-24 w-full text-(--tone-highlight)/55" />
      <input
        type="range"
        aria-label="Posição"
        aria-valuetext={formatDuration(position)}
        min={0}
        max={recording.durationSeconds}
        step={0.1}
        value={position}
        disabled={isLocked}
        onChange={(event) => setDragged(event.target.valueAsNumber)}
        onPointerUp={commitSeek}
        onKeyUp={commitSeek}
        onBlur={commitSeek}
        className="w-full accent-primary disabled:opacity-50"
      />
      <div className="flex flex-wrap items-center gap-3">
        <Button variant="primary" size="lg" onClick={player.toggle} disabled={isLocked}>
          {player.isPlaying ? (
            <Pause size={14} fill="currentColor" aria-hidden="true" />
          ) : (
            <Play size={14} fill="currentColor" aria-hidden="true" />
          )}
          {player.isPlaying ? "Pausar" : "Tocar"}
        </Button>
        <span className="text-md text-muted tabular-nums">
          {formatDuration(position)} / {formatDuration(recording.durationSeconds)}
        </span>
        <div className="ml-auto flex gap-2">
          {recording.tracks.map(({ kind, deviceName }) => {
            const isMuted = player.muted.includes(kind);
            return (
              <Button
                key={kind}
                size="sm"
                title={deviceName}
                aria-label={`Silenciar ${audioSourceLabels[kind].name}`}
                aria-pressed={isMuted}
                disabled={isLocked}
                onClick={() => player.toggleMuted(kind)}
                className={isMuted ? "text-faint line-through" : undefined}
              >
                {isMuted ? <VolumeX size={17} aria-hidden="true" /> : <DeviceIcon kind={kind} />}
                {audioSourceLabels[kind].name}
              </Button>
            );
          })}
        </div>
      </div>
      {isLocked && <p className="text-sm text-muted">Pare a gravação para ouvir.</p>}
    </section>
  );
}
