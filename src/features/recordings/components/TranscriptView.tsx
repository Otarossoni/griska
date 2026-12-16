import type { Ref } from "react";
import { cn } from "@/lib/cn";
import { formatDuration } from "@/lib/format-duration";
import type { TranscriptLine } from "@/lib/use-transcription";

const speakers = {
  microphone: { name: "Você", color: "text-primary" },
  system: { name: "Participantes", color: "text-system" },
};

type TranscriptViewProps = {
  lines: TranscriptLine[];
  ref: Ref<HTMLElement>;
};

export function TranscriptView({ lines, ref }: TranscriptViewProps) {
  return (
    <section
      ref={ref}
      tabIndex={-1}
      aria-labelledby="transcript-title"
      className="scroll-mt-5 rounded-xl border border-line bg-surface-translucent px-4.5 pt-4 pb-1.5 outline-none"
    >
      <h2 id="transcript-title" className="mb-1.5 text-lg font-bold">
        Transcrição
      </h2>
      {lines.length === 0 && (
        <p className="border-t border-line-subtle py-3 text-md text-muted">
          Nenhuma fala encontrada
        </p>
      )}
      {lines.map(({ kind, start, text }, index) => (
        <div key={index} className="flex gap-4 border-t border-line-subtle py-3">
          <span className="w-12 shrink-0 text-sm leading-[1.6] text-subtle tabular-nums">
            {formatDuration(start)}
          </span>
          <span
            className={cn(
              "w-24 shrink-0 text-sm leading-[1.6] font-semibold",
              speakers[kind].color,
            )}
          >
            {speakers[kind].name}
          </span>
          <p className="min-w-0 flex-1 text-md leading-[1.6] break-words text-soft select-text">
            {text}
          </p>
        </div>
      ))}
    </section>
  );
}
