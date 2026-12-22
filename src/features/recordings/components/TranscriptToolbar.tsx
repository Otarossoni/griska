import * as DropdownMenu from "@radix-ui/react-dropdown-menu";
import { ChevronDown, ChevronUp, ExternalLink, FileDown, NotebookPen, Search } from "lucide-react";
import type { KeyboardEvent, Ref } from "react";
import { Button } from "@/components/ui/Button";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import type { useTranscriptSearch } from "@/lib/transcript-search";

export type TranscriptFormat = "markdown" | "text";

type TranscriptToolbarProps = {
  search: ReturnType<typeof useTranscriptSearch>;
  isExporting: boolean;
  onExport: (format: TranscriptFormat) => void;
  /** `undefined` when it is not connected. */
  obsidian?: { isSent: boolean; isBusy: boolean; onSend: () => void; onOpen: () => void };
  inputRef: Ref<HTMLInputElement>;
  className?: string;
};

const moveClass =
  "grid size-6 place-items-center rounded-sm text-muted transition-colors duration-120 enabled:hover:bg-surface-active enabled:hover:text-foreground disabled:opacity-40";

const itemClass =
  "flex h-8.5 items-center rounded-md px-2.5 text-md text-soft outline-none data-disabled:opacity-40 data-highlighted:bg-surface-hover data-highlighted:text-foreground";

/** Search in the transcript, and what can be made of it. */
export function TranscriptToolbar({
  search,
  isExporting,
  onExport,
  obsidian,
  inputRef,
  className,
}: TranscriptToolbarProps) {
  const { transcript: texts, obsidian: obsidianTexts } = useI18n().t.recording;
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
      {obsidian && (
        <Button
          size="sm"
          disabled={obsidian.isBusy}
          onClick={obsidian.isSent ? obsidian.onOpen : obsidian.onSend}
        >
          {obsidian.isSent ? (
            <ExternalLink size={14} strokeWidth={1.75} aria-hidden="true" />
          ) : (
            <NotebookPen size={14} strokeWidth={1.75} aria-hidden="true" />
          )}
          {obsidian.isSent ? obsidianTexts.open : obsidianTexts.send}
        </Button>
      )}
      <DropdownMenu.Root modal={false}>
        <DropdownMenu.Trigger asChild>
          <Button size="sm" aria-label={texts.export.label} disabled={isExporting}>
            <FileDown size={14} strokeWidth={1.75} aria-hidden="true" />
            {texts.export.label}
            <ChevronDown size={14} strokeWidth={1.75} aria-hidden="true" />
          </Button>
        </DropdownMenu.Trigger>
        <DropdownMenu.Portal>
          <DropdownMenu.Content
            align="end"
            sideOffset={6}
            collisionPadding={12}
            className="z-40 flex min-w-44 flex-col rounded-xl border border-line-strong bg-menu p-1.25 shadow-menu"
          >
            {(["markdown", "text"] as const).map((format) => (
              <DropdownMenu.Item
                key={format}
                onSelect={() => onExport(format)}
                className={itemClass}
              >
                {texts.export[format]}
              </DropdownMenu.Item>
            ))}
            {obsidian?.isSent && (
              <>
                <DropdownMenu.Separator className="mx-1 my-1.25 h-px bg-line" />
                <DropdownMenu.Item
                  disabled={obsidian.isBusy}
                  onSelect={obsidian.onSend}
                  className={itemClass}
                >
                  {obsidianTexts.sendAgain}
                </DropdownMenu.Item>
              </>
            )}
          </DropdownMenu.Content>
        </DropdownMenu.Portal>
      </DropdownMenu.Root>
    </div>
  );
}
