import { Pause, Play, RotateCcw, RotateCw, Volume1 } from "lucide-react";
import { Button } from "@/components/ui/Button";
import { useI18n } from "@/i18n/i18n";
import { formatDuration } from "@/lib/format-duration";
import type { RecordingPlayer } from "@/lib/use-player";
import { SeekBar } from "./SeekBar";
import { VolumeSlider } from "./VolumeSlider";

const SKIP_SECONDS = 10;
const SPEEDS = [0.75, 1, 1.25, 1.5, 2];

const skipClass =
  "grid size-9.5 place-items-center rounded-full text-soft transition-colors duration-120 hover:bg-surface-hover hover:text-foreground disabled:pointer-events-none disabled:opacity-50";

type PlayerProps = {
  player: RecordingPlayer;
  levels: number[];
  durationSeconds: number;
  /** While recording, playing would put this audio in the new recording. */
  isLocked: boolean;
};

export function Player({ player, levels, durationSeconds, isLocked }: PlayerProps) {
  const { positionSeconds, speed } = player;
  const PlayIcon = player.isPlaying ? Pause : Play;
  const { t, language } = useI18n();
  const texts = t.recording.player;

  const skip = (seconds: number) =>
    void player.seek(Math.min(durationSeconds, Math.max(0, positionSeconds + seconds)));

  return (
    <section
      aria-label={texts.label}
      className="flex flex-col gap-2.5 rounded-xl border border-line bg-surface-translucent px-5 pt-4.5 pb-3.5"
    >
      <SeekBar
        levels={levels}
        positionSeconds={positionSeconds}
        durationSeconds={durationSeconds}
        disabled={isLocked}
        onSeek={player.seek}
        onToggle={player.toggle}
      />
      <div className="flex items-center gap-3">
        <span className="flex-1 text-sm whitespace-nowrap tabular-nums">
          {formatDuration(positionSeconds)}{" "}
          <span className="text-faint">/ {formatDuration(durationSeconds)}</span>
        </span>
        <div className="flex items-center gap-2.5">
          <button
            type="button"
            aria-label={texts.back}
            title={texts.backHint}
            disabled={isLocked}
            onClick={() => skip(-SKIP_SECONDS)}
            className={skipClass}
          >
            <RotateCcw size={19} strokeWidth={1.75} aria-hidden="true" />
          </button>
          <button
            type="button"
            aria-label={player.isPlaying ? texts.pause : texts.play}
            disabled={isLocked}
            onClick={player.toggle}
            className="grid size-11.5 place-items-center rounded-full bg-primary text-primary-foreground transition-colors duration-120 hover:bg-primary-hover disabled:pointer-events-none disabled:opacity-50"
          >
            <PlayIcon size={18} fill="currentColor" strokeWidth={1} aria-hidden="true" />
          </button>
          <button
            type="button"
            aria-label={texts.forward}
            title={texts.forwardHint}
            disabled={isLocked}
            onClick={() => skip(SKIP_SECONDS)}
            className={skipClass}
          >
            <RotateCw size={19} strokeWidth={1.75} aria-hidden="true" />
          </button>
        </div>
        <div className="flex flex-1 items-center justify-end gap-2.5">
          <Button
            size="sm"
            aria-label={texts.speed}
            title={texts.speed}
            disabled={isLocked}
            onClick={() =>
              player.setSpeed(SPEEDS[(SPEEDS.indexOf(speed) + 1) % SPEEDS.length] ?? 1)
            }
            className="min-w-13 justify-center"
          >
            {speed.toLocaleString(language)}×
          </Button>
          <Volume1 size={16} strokeWidth={1.75} aria-hidden="true" className="text-muted" />
          <VolumeSlider
            label={texts.volume}
            value={player.volume}
            disabled={isLocked}
            onChange={player.setVolume}
            className="w-27.5"
          />
        </div>
      </div>
      {isLocked && <p className="text-sm text-muted">{t.common.stopRecordingToListen}</p>}
    </section>
  );
}
