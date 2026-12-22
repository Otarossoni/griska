import { ChevronDown, ChevronUp, Search } from "lucide-react";
import type { KeyboardEvent, Ref } from "react";
import { ExportMenu, type TextFormat } from "@/components/ui/ExportMenu";
import { ObsidianButton, SendAgainItem } from "@/components/ui/ObsidianButton";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import type { useTranscriptSearch } from "@/lib/transcript-search";
import type { ObsidianNote } from "@/lib/use-obsidian-note";

type TranscriptToolbarProps = {
  search: ReturnType<typeof useTranscriptSearch>;
  isExporting: boolean;
  onExport: (format: TextFormat) => void;
  /** `undefined` when it is not connected. */
  obsidian?: ObsidianNote;
  inputRef: Ref<HTMLInputElement>;
  className?: string;
};

const moveClass =
  "grid size-6 place-items-center rounded-sm text-muted transition-colors duration-120 enabled:hover:bg-surface-active enabled:hover:text-foreground disabled:opacity-40";

/** Search in the transcript, and what can be made of it. */
export function TranscriptToolbar({
  search,
  isExporting,
  onExport,
  obsidian,
  inputRef,
  className,
}: TranscriptToolbarProps) {
  const texts = useI18n().t.recording.transcript;
  const { term, hits, current } = search;
  const hasTerm = term.trim() !== "";

  function handleKey(event: KeyboardEvent<HTMLInputElement>) {
    if (event.key === "Enter") {
      event.preventDefault();
      if (event.shiftKey) search.previous();
      else search.next();
    } else if (event.key === "Escape") {
      // Only takes the key from others when there is something to clear.
      if (term) event.preventDefault();
      search.clear();
    }
  }

  return (
    <div className={cn("flex items-center gap-2", className)}>
      <label className="flex h-8 max-w-90 min-w-0 flex-1 items-center gap-2 rounded-md border border-line-control bg-surface pr-1 pl-2.5 transition-colors duration-120 focus-within:border-primary">
        <Search size={14} strokeWidth={1.75} aria-hidden="true" className="shrink-0 text-faint" />
        <input
          ref={inputRef}
          type="search"
          value={term}
          aria-label={texts.search.placeholder}
          placeholder={texts.search.placeholder}
          onChange={(event) => search.setTerm(event.target.value)}
          onKeyDown={handleKey}
          className="min-w-0 flex-1 bg-transparent text-sm text-foreground outline-none placeholder:text-faint [&::-webkit-search-cancel-button]:hidden"
        />
        <span aria-live="polite" className="contents">
          {hasTerm && (
            <span className="flex shrink-0 animate-screen items-center gap-0.5">
              <span
                className={cn(
                  "px-1 text-xs whitespace-nowrap tabular-nums",
                  hits.length ? "text-muted" : "text-warning",
                )}
              >
                {hits.length ? texts.search.count(current + 1, hits.length) : texts.search.none}
              </span>
              <span aria-hidden="true" className="mx-0.5 h-4 w-px bg-line-control" />
              <button
                type="button"
                aria-label={texts.search.previous}
                title={texts.search.previous}
                disabled={hits.length === 0}
                onClick={search.previous}
                className={moveClass}
              >
                <ChevronUp size={15} strokeWidth={1.75} aria-hidden="true" />
              </button>
              <button
                type="button"
                aria-label={texts.search.next}
                title={texts.search.next}
                disabled={hits.length === 0}
                onClick={search.next}
                className={moveClass}
              >
                <ChevronDown size={15} strokeWidth={1.75} aria-hidden="true" />
              </button>
            </span>
          )}
        </span>
      </label>
      <span className="flex-1" />
      {obsidian && <ObsidianButton note={obsidian} />}
      <ExportMenu isExporting={isExporting} onExport={onExport}>
        {obsidian && <SendAgainItem note={obsidian} />}
      </ExportMenu>
    </div>
  );
}
