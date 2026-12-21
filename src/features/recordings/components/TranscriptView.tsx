import type { MouseEvent, Ref } from "react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import { formatDuration } from "@/lib/format-duration";
import type { RecordingPlayer } from "@/lib/use-player";
import type { TranscriptLine } from "@/lib/use-transcription";

const speakerColors = { microphone: "text-primary", system: "text-system" };

/** A jump lands on a sample, which may be slightly before the start of the line. */
const TOLERANCE_SECONDS = 0.05;

type TranscriptViewProps = {
  lines: TranscriptLine[];
  player: Pick<RecordingPlayer, "isPlaying" | "positionSeconds" | "playFrom">;
  /** Whether the audio cannot be played. */
  isLocked: boolean;
  isSavingMarkdown: boolean;
  onSaveMarkdown: () => void;
  ref: Ref<HTMLElement>;
};

/** What was said. Clicking on a line plays the recording from there. */
export function TranscriptView({
  lines,
  player,
  isLocked,
  isSavingMarkdown,
  onSaveMarkdown,
  ref,
}: TranscriptViewProps) {
  const texts = useI18n().t.recording.transcript;
  const { isPlaying, positionSeconds, playFrom } = player;
  // They are in order.
  const current =
    isPlaying || positionSeconds > 0
      ? lines.filter(({ start }) => start <= positionSeconds + TOLERANCE_SECONDS).length - 1
      : -1;

  function handleClick(event: MouseEvent, start: number) {
    const isButton = event.target instanceof Element && event.target.closest("button") !== null;
    // The end of a selection is a click too, and the user only wants to copy the text.
    const isSelecting = window.getSelection()?.isCollapsed === false;
    if (isButton || !isSelecting) playFrom(start);
  }

  return (
    <section
      ref={ref}
      tabIndex={-1}
      aria-labelledby="transcript-title"
      className="scroll-mt-5 rounded-xl border border-line bg-surface-translucent px-4.5 pt-4 pb-1.5 outline-none"
    >
      <div className="mb-1.5 flex items-center justify-between gap-3">
        <h2 id="transcript-title" className="text-lg font-bold">
          {texts.title}
        </h2>
        <button
          type="button"
          aria-label={texts.saveMarkdown}
          title={texts.saveMarkdown}
          disabled={isSavingMarkdown}
          onClick={onSaveMarkdown}
          className="-mr-1.5 grid h-7 place-items-center rounded-sm px-1.5 font-mono text-xs font-semibold text-muted -outline-offset-2 transition-colors duration-120 enabled:hover:bg-surface-active enabled:hover:text-foreground disabled:opacity-40"
        >
          .md
        </button>
      </div>
      {lines.length === 0 && (
        <p className="border-t border-line-subtle py-3 text-md text-muted">
          {texts.empty}
        </p>
      )}
      {lines.map(({ kind, start, text }, index) => (
        <div
          key={index}
          aria-current={index === current ? "true" : undefined}
          onClick={isLocked ? undefined : (event) => handleClick(event, start)}
          className={cn(
            "-mx-4.5 flex gap-4 border-t border-line-subtle px-4.5 py-3 transition-colors duration-120",
            index === current && "bg-surface-active",
            !isLocked && "cursor-pointer",
            !isLocked && index !== current && "hover:bg-surface-hover",
          )}
        >
          {/* For the keyboard and screen readers. Its click reaches the line. */}
          <button
            type="button"
            aria-label={texts.playFrom(formatDuration(start))}
            disabled={isLocked}
            className="w-12 shrink-0 self-start text-left text-sm leading-[1.6] text-subtle tabular-nums"
          >
            {formatDuration(start)}
          </button>
          <span
            className={cn(
              "w-24 shrink-0 text-sm leading-[1.6] font-semibold",
              speakerColors[kind],
            )}
          >
            {texts.speakers[kind]}
          </span>
          <p className="min-w-0 flex-1 text-md leading-[1.6] break-words text-soft select-text">
            {text}
          </p>
        </div>
      ))}
    </section>
  );
}
