import type { MouseEvent } from "react";
import { Waveform } from "./Waveform";
import { formatDuration } from "@/lib/format-duration";
import { recordingBadge, recordingTone, type Recording } from "@/lib/recording";

type RecordingCardProps = {
  recording: Recording;
  onOpen: (id: string, event: MouseEvent) => void;
};

export function RecordingCard({ recording, onOpen }: RecordingCardProps) {
  const badge = recordingBadge(recording);

  return (
    <button
      type="button"
      onClick={(event) => onOpen(recording.id, event)}
      data-tone={recordingTone(recording.id)}
      className="group relative h-38 w-full overflow-hidden text-left rounded-xl border border-line-strong transition-colors duration-150 hover:border-line-control-hover"
    >
      <div className="cover-gradient absolute inset-0 transition-transform duration-350 group-hover:scale-[1.035]">
        <div className="cover-dots absolute inset-0" />
        <Waveform
          levels={recording.waveform}
          className="absolute top-[24%] left-[14%] h-[38%] w-[72%] text-(--tone-highlight)/55"
        />
      </div>
      {badge && (
        // In the library, it makes room for the button of the menu while that one is in sight.
        <span className="absolute top-2 left-2 rounded-sm bg-background/70 px-1.5 py-0.5 text-2xs text-soft transition-transform duration-120 group-has-[[aria-haspopup]]/item:group-hover/item:translate-x-7.5 group-has-[[aria-haspopup]:focus-visible]/item:translate-x-7.5 group-has-[[aria-haspopup][data-state=open]]/item:translate-x-7.5">
          {badge}
        </span>
      )}
      <div className="absolute inset-x-0 bottom-0 flex items-end justify-between gap-2 bg-cover-caption px-2.5 pt-5.5 pb-2">
        <h3 title={recording.title} className="truncate text-sm font-bold text-foreground">
          {recording.title}
        </h3>
        <span className="shrink-0 text-2xs text-soft">
          {formatDuration(recording.durationSeconds)}
        </span>
      </div>
    </button>
  );
}
