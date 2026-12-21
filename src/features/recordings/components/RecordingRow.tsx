import type { MouseEvent, ReactNode } from "react";
import { Waveform } from "@/components/ui/Waveform";
import { cn } from "@/lib/cn";
import { formatBytes } from "@/lib/format-bytes";
import { formatDuration } from "@/lib/format-duration";
import { formatRecordedAt } from "@/lib/format-recorded-at";
import { recordingBadge, recordingTone, type Recording } from "@/lib/recording";
import { RECORDING_ID_ATTRIBUTE } from "../use-library-keys";

const THUMBNAIL_BARS = 8;

type RecordingRowProps = {
  recording: Recording;
  isSelected: boolean;
  onOpen: (id: string, event: MouseEvent) => void;
  /** Shown over the thumbnail. */
  checkbox: ReactNode;
  /** Shown at the end, before the menu. */
  playButton: ReactNode;
  /** Shown at the end. */
  menu: ReactNode;
};

export function RecordingRow({
  recording,
  isSelected,
  onOpen,
  checkbox,
  playButton,
  menu,
}: RecordingRowProps) {
  const badge = recordingBadge(recording);

  return (
    <li
      {...{ [RECORDING_ID_ATTRIBUTE]: recording.id }}
      className="group/item relative border-t border-line-subtle first:border-t-0"
    >
      <button
        type="button"
        onClick={(event) => onOpen(recording.id, event)}
        data-tone={recordingTone(recording.id)}
        className={cn(
          "flex w-full items-center gap-3.5 py-2 pr-21 pl-2.5 text-left text-sm -outline-offset-2",
          isSelected ? "bg-surface-active" : "hover:bg-surface-hover",
        )}
      >
      <span className="cover-gradient grid size-10 shrink-0 place-items-center rounded-md border border-line-strong text-(--tone-highlight)">
        <Waveform
          levels={recording.waveform.slice(0, THUMBNAIL_BARS)}
          strokeWidth={2}
          className="h-4 w-6"
        />
      </span>
      <div className="flex min-w-0 flex-1 flex-col gap-0.5">
        <h3 title={recording.title} className="truncate text-base font-semibold">
          {recording.title}
        </h3>
        <span className="text-xs text-subtle">
          {formatRecordedAt(recording.recordedAt)}
          {badge && ` · ${badge}`}
        </span>
      </div>
      <Waveform
        levels={recording.waveform}
        strokeWidth={2}
        className="h-6.5 w-45 shrink-0 text-(--tone-highlight)/55"
      />
      <span className="w-15 text-right text-soft">{formatDuration(recording.durationSeconds)}</span>
      <span className="w-17.5 text-right text-subtle">{formatBytes(recording.sizeBytes)}</span>
      <span className="w-10 text-right text-2xs text-faint uppercase">{recording.format}</span>
      </button>
      {checkbox}
      {playButton}
      {menu}
    </li>
  );
}
