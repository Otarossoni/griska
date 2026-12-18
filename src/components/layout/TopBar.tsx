import { ChevronRight, Search, X } from "lucide-react";
import { Button } from "@/components/ui/Button";
import { useI18n } from "@/i18n/i18n";
import type { Recorder } from "@/lib/use-recorder";

type TopBarProps = {
  title: string;
  /** Screen that contains the current one, shown as a way back. */
  parent?: { title: string; onOpen: () => void };
  recorder: Recorder;
  /** Starting and searching recordings. Hidden on the dictation screen, which is only for dictating. */
  hasRecordingActions: boolean;
  query: string;
  onQueryChange: (query: string) => void;
};

export function TopBar({
  title,
  parent,
  recorder,
  hasRecordingActions,
  query,
  onQueryChange,
}: TopBarProps) {
  const { t } = useI18n();
  return (
    <header className="@container flex h-16 shrink-0 items-center gap-3 border-b border-line-subtle px-5.5">
      <div className="flex min-w-0 flex-1 items-center gap-2 text-xl font-semibold">
        {parent && (
          <>
            <button
              type="button"
              onClick={parent.onOpen}
              className="-ml-1.5 rounded-sm px-1.5 py-1 text-muted transition-colors duration-120 hover:bg-surface-hover hover:text-foreground"
            >
              {parent.title}
            </button>
            <ChevronRight size={14} aria-hidden="true" className="shrink-0 text-faint" />
          </>
        )}
        <span className="truncate">{title}</span>
      </div>

      {hasRecordingActions && (
        <>
          <Button onClick={recorder.start} disabled={!recorder.canStart}>
            <span className="size-2 rounded-full bg-record" />
            {t.topBar.newRecording}
          </Button>

          <label className="flex h-9 w-70 items-center @max-[640px]:w-52 gap-2 rounded-lg border border-line bg-surface px-3 text-faint focus-within:border-primary">
            <span className="sr-only">{t.topBar.search}</span>
            <input
              value={query}
              onChange={(event) => onQueryChange(event.target.value)}
              placeholder={t.topBar.search}
              className="min-w-0 flex-1 bg-transparent text-md text-foreground outline-none placeholder:text-faint"
            />
            {query ? (
              <button
                type="button"
                aria-label={t.topBar.clearSearch}
                onClick={() => onQueryChange("")}
                className="text-muted hover:text-foreground"
              >
                <X size={13} strokeWidth={2} aria-hidden="true" />
              </button>
            ) : (
              <Search size={14} strokeWidth={1.75} aria-hidden="true" />
            )}
          </label>
        </>
      )}
    </header>
  );
}
