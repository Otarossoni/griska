import type { MouseEvent } from "react";
import { Button } from "@/components/ui/Button";
import { RecordingCard } from "@/components/ui/RecordingCard";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import { formatBytes } from "@/lib/format-bytes";
import { formatRecordedAt } from "@/lib/format-recorded-at";
import type { Recording } from "@/lib/recording";
import type { Recorder } from "@/lib/use-recorder";
import { EmptyLibrary } from "./components/EmptyLibrary";
import { LibraryToolbar } from "./components/LibraryToolbar";
import { RecordingMenu } from "./components/RecordingMenu";
import { RecordingRow } from "./components/RecordingRow";
import { SelectCheckbox } from "./components/SelectCheckbox";
import { SelectionBar } from "./components/SelectionBar";
import type { Library } from "./use-library";
import { useSelection, type Selection } from "./use-selection";
import type { Notify } from "@/lib/notices";

type RecordingsProps = {
  library: Library;
  recorder: Recorder;
  isLoading: boolean;
  onOpen: (id: string) => void;
  /** A problem, unless a copy says it worked. */
  onError: Notify;
};

type LibraryContentProps = Pick<RecordingsProps, "library" | "onOpen" | "onError"> & {
  selection: Selection;
};

function LibraryContent({ library, selection, onOpen, onError }: LibraryContentProps) {
  const { items, view, reset } = library;
  const { t } = useI18n();

  /** While selecting, a click anywhere on a recording marks it. */
  function handleOpen(id: string, event: MouseEvent) {
    if (selection.isSelecting) selection.toggle(id, event.shiftKey);
    else onOpen(id);
  }

  /** The bar of the selection has the actions while selecting. */
  const menuOf = (recording: Recording, align: "start" | "end", className: string) =>
    !selection.isSelecting && (
      <RecordingMenu
        recording={recording}
        canRename
        align={align}
        onNotice={onError}
        className={cn("absolute", className)}
      />
    );

  if (items.length === 0) {
    return (
      <div className="flex flex-col items-center gap-2 px-5 py-16 text-center">
        <p className="text-xl font-semibold">{t.recordings.nothingFound}</p>
        <p className="text-md text-muted">{t.recordings.nothingMatches}</p>
        <Button className="mt-2" onClick={reset}>
          {t.recordings.resetSearch}
        </Button>
      </div>
    );
  }

  if (view === "list") {
    return (
      <ul className="overflow-hidden rounded-xl border border-line bg-surface-translucent">
        {items.map((recording) => (
          <RecordingRow
            key={recording.id}
            recording={recording}
            isSelected={selection.isSelected(recording.id)}
            onOpen={handleOpen}
            checkbox={
              <SelectCheckbox
                recording={recording}
                selection={selection}
                className="top-1/2 left-4.5 -translate-y-1/2"
              />
            }
            menu={menuOf(
              recording,
              "end",
              "top-1/2 right-4 -translate-y-1/2 text-muted hover:bg-surface-active hover:text-foreground data-[state=open]:text-foreground",
            )}
          />
        ))}
      </ul>
    );
  }

  return (
    <ul className="grid grid-cols-[repeat(auto-fill,minmax(190px,1fr))] gap-x-3 gap-y-3.5">
      {items.map((recording) => (
        <li key={recording.id} className="flex flex-col gap-2">
          <div className="group/item relative flex">
            <RecordingCard recording={recording} onOpen={handleOpen} />
            {selection.isSelected(recording.id) && (
              <div
                aria-hidden="true"
                className="pointer-events-none absolute inset-0 rounded-xl border-2 border-primary"
              />
            )}
            <SelectCheckbox
              recording={recording}
              selection={selection}
              className="top-2 right-2"
            />
            {menuOf(
              recording,
              "start",
              "top-2 left-2 border border-muted bg-background/80 opacity-0 group-hover/item:opacity-100 hover:border-foreground focus-visible:opacity-100 data-[state=open]:opacity-100",
            )}
          </div>
          <div className="flex justify-between gap-2 px-0.5 text-xs text-subtle">
            <span>{formatRecordedAt(recording.recordedAt)}</span>
            <span>{formatBytes(recording.sizeBytes)}</span>
          </div>
        </li>
      ))}
    </ul>
  );
}

export function Recordings({ library, recorder, isLoading, onOpen, onError }: RecordingsProps) {
  const { items, totalCount } = library;
  const selection = useSelection(items);
  const { t } = useI18n();
  // Loading takes a few milliseconds; nothing is better than flashing an empty library.
  if (isLoading) return null;

  return (
    <div className="mx-auto flex max-w-content animate-screen flex-col gap-4 px-5.5 pt-5 pb-7">
      {totalCount === 0 ? (
        <EmptyLibrary recorder={recorder} />
      ) : (
        <>
          {selection.isSelecting ? (
            <SelectionBar selection={selection} onError={onError} />
          ) : (
            <LibraryToolbar library={library} />
          )}
          <p className="text-sm text-subtle">
            {t.recordings.count(items.length, totalCount)} ·{" "}
            {formatBytes(items.reduce((total, { sizeBytes }) => total + sizeBytes, 0))}
          </p>
          <LibraryContent
            library={library}
            selection={selection}
            onOpen={onOpen}
            onError={onError}
          />
        </>
      )}
    </div>
  );
}
