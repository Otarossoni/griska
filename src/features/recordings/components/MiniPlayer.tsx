import { Pause, Play } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { formatDuration } from "@/lib/format-duration";
import type { RecordingPlayer } from "@/lib/use-player";
import { SeekBar } from "./SeekBar";

type MiniPlayerProps = {
  player: RecordingPlayer;
  levels: number[];
  durationSeconds: number;
  isLocked: boolean;
};

/** The player, small, while the big one is out of view. */
export function MiniPlayer({ player, levels, durationSeconds, isLocked }: MiniPlayerProps) {
  const texts = useI18n().t.recording.player;
  const PlayIcon = player.isPlaying ? Pause : Play;
  return (
    <div className="flex animate-screen items-center gap-3 rounded-xl border border-line bg-surface-translucent px-3 py-2 shadow-menu backdrop-blur-md">
      <button
        type="button"
        aria-label={player.isPlaying ? texts.pause : texts.play}
        disabled={isLocked}
        onClick={player.toggle}
        className="grid size-8 shrink-0 place-items-center rounded-full bg-primary text-primary-foreground transition-colors duration-120 hover:bg-primary-hover disabled:pointer-events-none disabled:opacity-50"
      >
        <PlayIcon size={14} fill="currentColor" strokeWidth={1} aria-hidden="true" />
      </button>
      <div className="min-w-0 flex-1">
        <SeekBar
          levels={levels}
          positionSeconds={player.positionSeconds}
          durationSeconds={durationSeconds}
          disabled={isLocked}
          onSeek={player.seek}
          onToggle={player.toggle}
          className="h-7"
        />
      </div>
      <span className="text-sm whitespace-nowrap tabular-nums">
        {formatDuration(player.positionSeconds)}{" "}
        <span className="text-faint">/ {formatDuration(durationSeconds)}</span>
      </span>
    </div>
  );
}
