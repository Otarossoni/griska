import { Pause, Play } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import { recordingTone, type Recording } from "@/lib/recording";

type PlayButtonProps = {
  recording: Recording;
  isPlaying: boolean;
  /** While recording, playing would put this audio in the new recording. */
  isLocked: boolean;
  onToggle: (id: string) => void;
  /**
   * Over the cover, it takes the color of the recording, in the gap that `cover-wave` opens. It
   * appears when hovering the closest `group/item`, or while playing.
   */
  variant: "cover" | "row";
  className?: string;
};

/** Plays a recording without opening it. */
export function PlayButton({
  recording,
  isPlaying,
  isLocked,
  onToggle,
  variant,
  className,
}: PlayButtonProps) {
  const { t } = useI18n();
  const Icon = isPlaying ? Pause : Play;
  const label = isPlaying ? t.recording.player.pause : t.recording.player.play;

  return (
    <button
      type="button"
      aria-label={`${label}: ${recording.title}`}
      title={isLocked ? t.common.stopRecordingToListen : label}
      disabled={isLocked}
      data-tone={variant === "cover" ? recordingTone(recording.id) : undefined}
      data-cover-play={variant === "cover" ? (isPlaying ? "playing" : "idle") : undefined}
      onClick={() => onToggle(recording.id)}
      className={cn(
        "absolute grid place-items-center transition",
        variant === "cover"
          ? "top-[43%] left-1/2 size-10 -translate-1/2 rounded-full border border-(--tone-highlight)/45 bg-(--tone-highlight)/15 text-(--tone-highlight) duration-200 not-disabled:group-hover/item:opacity-100 hover:border-(--tone-highlight) hover:bg-(--tone-highlight)/30 focus-visible:opacity-100 disabled:group-hover/item:opacity-50 disabled:hover:border-(--tone-highlight)/45 disabled:hover:bg-(--tone-highlight)/15"
          : "size-7 rounded-md duration-120 hover:bg-surface-active hover:text-foreground disabled:opacity-40 disabled:hover:bg-transparent",
        variant === "cover" && !isPlaying && "opacity-0",
        variant === "row" && (isPlaying ? "text-primary" : "text-muted"),
        className,
      )}
    >
      <Icon
        size={variant === "cover" ? 16 : 14}
        fill="currentColor"
        strokeWidth={1}
        aria-hidden="true"
      />
    </button>
  );
}
