import { useState, type KeyboardEvent, type PointerEvent } from "react";
import { Waveform } from "@/components/ui/Waveform";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import { formatDuration } from "@/lib/format-duration";

const KEY_STEP_SECONDS = 5;

type SeekBarProps = {
  levels: number[];
  positionSeconds: number;
  durationSeconds: number;
  disabled: boolean;
  onSeek: (seconds: number) => Promise<void>;
  onToggle: () => void;
  /** The height, when not the usual one. */
  className?: string;
};

/** The waveform of the recording. Clicking or dragging on it changes the position. */
export function SeekBar({
  levels,
  positionSeconds,
  durationSeconds,
  disabled,
  onSeek,
  onToggle,
  className,
}: SeekBarProps) {
  /** Position under the pointer. The audio only jumps when it is released. */
  const [dragged, setDragged] = useState<number>();
  const { t } = useI18n();
  const position = Math.min(dragged ?? positionSeconds, durationSeconds);
  const percent = durationSeconds > 0 ? (position / durationSeconds) * 100 : 0;

  function follow(event: PointerEvent<HTMLDivElement>) {
    const { left, width } = event.currentTarget.getBoundingClientRect();
    const fraction = Math.min(1, Math.max(0, (event.clientX - left) / width));
    setDragged(fraction * durationSeconds);
  }

  async function commit() {
    if (dragged === undefined) return;
    await onSeek(dragged);
    setDragged(undefined);
  }

  function handleKey(event: KeyboardEvent) {
    const steps: Record<string, number> = {
      ArrowLeft: -KEY_STEP_SECONDS,
      ArrowRight: KEY_STEP_SECONDS,
    };
    const step = steps[event.key];
    if (step !== undefined) void onSeek(positionSeconds + step);
    else if (event.key === " ") onToggle();
    else return;
    event.preventDefault();
  }

  return (
    <div
      role="slider"
      tabIndex={disabled ? -1 : 0}
      aria-label={t.recording.player.position}
      aria-disabled={disabled}
      aria-valuemin={0}
      aria-valuemax={Math.floor(durationSeconds)}
      aria-valuenow={Math.floor(position)}
      aria-valuetext={formatDuration(position)}
      onPointerDown={(event) => {
        if (event.button !== 0) return;
        event.currentTarget.setPointerCapture(event.pointerId);
        follow(event);
      }}
      onPointerMove={(event) => dragged !== undefined && event.buttons === 1 && follow(event)}
      onPointerUp={() => void commit()}
      onPointerCancel={() => setDragged(undefined)}
      onKeyDown={handleKey}
      className={cn(
        "relative h-27.5 touch-none rounded-sm",
        className,
        disabled ? "pointer-events-none opacity-50" : "cursor-pointer",
      )}
    >
      <Waveform levels={levels} className="absolute inset-0 size-full text-wave-rest" />
      <div className="absolute inset-0" style={{ clipPath: `inset(0 ${100 - percent}% 0 0)` }}>
        <Waveform levels={levels} className="size-full text-primary" />
      </div>
      {position > 0 && (
        <div
          className="pointer-events-none absolute -inset-y-1 w-0.5 rounded-2xs bg-foreground"
          style={{ left: `${percent}%` }}
        />
      )}
    </div>
  );
}
