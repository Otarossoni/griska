import {
  memo,
  useCallback,
  useEffect,
  useMemo,
  useRef,
  type MouseEvent,
  type ReactNode,
  type Ref,
} from "react";
import { useI18n } from "@/i18n/i18n";
import type { Messages } from "@/i18n/locales/pt-BR";
import { cn } from "@/lib/cn";
import { formatDuration } from "@/lib/format-duration";
import type { Hit } from "@/lib/transcript-search";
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
  /** Of a search, in order. */
  hits: Hit[];
  /** The hit being shown, or -1. */
  current: number;
  ref: Ref<HTMLElement>;
};

type Texts = Messages["recording"]["transcript"];
/** The hits of a line. `index` is the place of each one among all of them. */
type LineHits = { hit: Hit; index: number }[];
type OnPlay = (event: MouseEvent, start: number) => void;

/** What was said. Clicking on a line plays the recording from there. */
export function TranscriptView({
  lines,
  player,
  isLocked,
  hits,
  current: currentHit,
  ref,
}: TranscriptViewProps) {
  const texts = useI18n().t.recording.transcript;
  const { isPlaying, positionSeconds, playFrom } = player;
  // They are in order.
  const playing =
    isPlaying || positionSeconds > 0
      ? lines.filter(({ start }) => start <= positionSeconds + TOLERANCE_SECONDS).length - 1
      : -1;

  const listRef = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (currentHit < 0) return;
    const isCalm = window.matchMedia?.("(prefers-reduced-motion: reduce)").matches ?? true;
    listRef.current
      ?.querySelector(`mark[data-hit="${currentHit}"]`)
      ?.scrollIntoView({ block: "center", behavior: isCalm ? "auto" : "smooth" });
  }, [currentHit, hits]);

  const latestPlayFrom = useRef(playFrom);
  useEffect(() => {
    latestPlayFrom.current = playFrom;
  });

  // Always the same function, or every line would be drawn again with each event of the player.
  const handleClick = useCallback((event: MouseEvent, start: number) => {
    const isButton = event.target instanceof Element && event.target.closest("button") !== null;
    // The end of a selection is a click too, and the user only wants to copy the text.
    const isSelecting = window.getSelection()?.isCollapsed === false;
    if (isButton || !isSelecting) latestPlayFrom.current(start);
  }, []);

  const hitsByLine = useMemo(() => {
    const byLine = new Map<number, LineHits>();
    hits.forEach((hit, index) => {
      const lineHits = byLine.get(hit.line);
      if (lineHits) lineHits.push({ hit, index });
      else byLine.set(hit.line, [{ hit, index }]);
    });
    return byLine;
  }, [hits]);

  return (
    <section
      ref={ref}
      tabIndex={-1}
      aria-labelledby="transcript-title"
      className="scroll-mt-5 rounded-xl border border-line bg-surface-translucent px-4.5 pt-4 pb-1.5 outline-none"
    >
      <h2 id="transcript-title" className="mb-1.5 text-lg font-bold">
        {texts.title}
      </h2>
      <div ref={listRef}>
      {lines.length === 0 && (
        <p className="border-t border-line-subtle py-3 text-md text-muted">
          {texts.empty}
        </p>
      )}
      <TranscriptLines
        lines={lines}
        playing={playing}
        isLocked={isLocked}
        hitsByLine={hitsByLine}
        currentHit={currentHit}
        texts={texts}
        onPlay={handleClick}
      />
      </div>
    </section>
  );
}

type TranscriptLinesProps = {
  lines: TranscriptLine[];
  /** The line being played, or -1. */
  playing: number;
  isLocked: boolean;
  hitsByLine: Map<number, LineHits>;
  currentHit: number;
  texts: Texts;
  onPlay: OnPlay;
};

/**
 * Only drawn again when a line changes, because the player updates the screen many times per
 * second and there may be thousands of lines.
 */
const TranscriptLines = memo(function TranscriptLines({
  lines,
  playing,
  isLocked,
  hitsByLine,
  currentHit,
  texts,
  onPlay,
}: TranscriptLinesProps) {
  return lines.map((line, index) => {
    const hits = hitsByLine.get(index);
    return (
      <TranscriptRow
        key={index}
        line={line}
        isPlaying={index === playing}
        isLocked={isLocked}
        hits={hits}
        currentHit={hits?.some((hit) => hit.index === currentHit) ? currentHit : -1}
        texts={texts}
        onPlay={onPlay}
      />
    );
  });
});

type TranscriptRowProps = {
  line: TranscriptLine;
  isPlaying: boolean;
  isLocked: boolean;
  hits: LineHits | undefined;
  /** The hit being shown, or -1 when it is in another line. */
  currentHit: number;
  texts: Texts;
  onPlay: OnPlay;
};

/** Every property must be the same between draws while the line does not change. */
const TranscriptRow = memo(function TranscriptRow({
  line: { kind, start, text },
  isPlaying,
  isLocked,
  hits,
  currentHit,
  texts,
  onPlay,
}: TranscriptRowProps) {
  return (
    <div
      aria-current={isPlaying ? "true" : undefined}
      onClick={isLocked ? undefined : (event) => onPlay(event, start)}
      className={cn(
        "-mx-4.5 flex gap-4 border-t border-line-subtle px-4.5 py-3 transition-colors duration-120",
        isPlaying && "bg-surface-active",
        !isLocked && "cursor-pointer",
        !isLocked && !isPlaying && "hover:bg-surface-hover",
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
        {highlight(text, hits, currentHit)}
      </p>
    </div>
  );
});

/** `text` with the hits of its line in `mark`, numbered as among all of them. */
function highlight(text: string, hits: LineHits | undefined, current: number): ReactNode {
  if (!hits) return text;
  const parts: ReactNode[] = [];
  let last = 0;
  hits.forEach(({ hit, index }) => {
    parts.push(text.slice(last, hit.start));
    parts.push(
      <mark
        key={index}
        data-hit={index}
        aria-current={index === current ? "true" : undefined}
        className={cn(
          "rounded-xs",
          index === current ? "bg-warning/70 text-background" : "bg-warning/25 text-foreground",
        )}
      >
        {text.slice(hit.start, hit.end)}
      </mark>,
    );
    last = hit.end;
  });
  parts.push(text.slice(last));
  return parts;
}
