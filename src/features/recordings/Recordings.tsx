import { invoke } from "@tauri-apps/api/core";
import type { MouseEvent } from "react";
import { Button } from "@/components/ui/Button";
import { ConfirmDialog } from "@/components/ui/ConfirmDialog";
import { PlayButton } from "@/components/ui/PlayButton";
import { RecordingCard } from "@/components/ui/RecordingCard";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import { formatBytes } from "@/lib/format-bytes";
import { formatRecordedAt } from "@/lib/format-recorded-at";
import type { Recording } from "@/lib/recording";
import { useLibraryPlayer, type LibraryPlayer } from "@/lib/use-player";
import type { Recorder } from "@/lib/use-recorder";
import { EmptyLibrary } from "./components/EmptyLibrary";
import { LibraryToolbar } from "./components/LibraryToolbar";
import { RecordingMenu } from "./components/RecordingMenu";
import { RecordingRow } from "./components/RecordingRow";
import { RenameDialog } from "./components/RenameDialog";
import { SelectCheckbox } from "./components/SelectCheckbox";
import { SelectionBar } from "./components/SelectionBar";
import type { Library } from "./use-library";
import { RECORDING_ID_ATTRIBUTE, useLibraryKeys, type KeyRequest } from "./use-library-keys";
import { useSelection, type Selection } from "./use-selection";
import type { Notify } from "@/lib/notices";

type RecordingsProps = {
  library: Library;
  recorder: Recorder;
  isLoading: boolean;
  /** Whether nothing can be played, because the microphone is in use. */
  isPlayerLocked: boolean;
  onOpen: (id: string) => void;
  /** A problem, unless a copy says it worked. */
  onError: Notify;
};

type LibraryContentProps = Pick<RecordingsProps, "library" | "isPlayerLocked" | "onOpen" | "onError"> & {
  selection: Selection;
  player: LibraryPlayer;
};

function LibraryContent({
  library,
  selection,
  player,
  isPlayerLocked,
  onOpen,
  onError,
}: LibraryContentProps) {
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
        showsKeys
        align={align}
        onNotice={onError}
        className={cn("absolute", className)}
      />
    );

  /** While selecting, only the one that is playing keeps it, to be paused. */
  function playButtonOf(recording: Recording, variant: "cover" | "row", className?: string) {
    const isPlaying = player.playingId === recording.id;
    if (recording.state === "failed" || (selection.isSelecting && !isPlaying)) return null;
    return (
      <PlayButton
        recording={recording}
        isPlaying={isPlaying}
        isLocked={isPlayerLocked}
        onToggle={player.toggle}
        variant={variant}
        className={className}
      />
    );
  }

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
            playButton={playButtonOf(recording, "row", "top-1/2 right-12.5 -translate-y-1/2")}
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
        <li
          key={recording.id}
          {...{ [RECORDING_ID_ATTRIBUTE]: recording.id }}
          className="flex flex-col gap-2"
        >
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
            {playButtonOf(recording, "cover")}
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

type KeyDialogsProps = {
  request: KeyRequest | undefined;
  onClose: () => void;
  selection: Selection;
  onError: Notify;
};

/** The questions of F2 and Del. */
function KeyDialogs({ request, onClose, selection, onError }: KeyDialogsProps) {
  const { t } = useI18n();
  const deleting = request?.action === "delete" ? request.recordings : [];

  async function run(command: string, args: Record<string, unknown>) {
    try {
      await invoke(command, args);
    } catch (error) {
      onError(String(error));
    }
  }

  function remove() {
    if (selection.isSelecting) selection.clear();
    void run("delete_recordings", { ids: deleting.map(({ id }) => id) });
  }

  const onOpenChange = (isOpen: boolean) => !isOpen && onClose();
  return (
    <>
      <RenameDialog
        key={request?.action === "rename" ? request.recording.id : undefined}
        isOpen={request?.action === "rename"}
        onOpenChange={onOpenChange}
        title={request?.action === "rename" ? request.recording.title : ""}
        onRename={(title) => {
          if (request?.action !== "rename") return;
          void run("rename_recording", { id: request.recording.id, title });
        }}
      />
      <ConfirmDialog
        isOpen={request?.action === "delete"}
        onOpenChange={onOpenChange}
        title={t.recordings.selection.confirmTitle(deleting.length)}
        description={t.recordings.selection.confirmDescription}
        cancelLabel={t.common.cancel}
        confirmLabel={t.common.delete}
        onConfirm={remove}
      />
    </>
  );
}

export function Recordings({
  library,
  recorder,
  isLoading,
  isPlayerLocked,
  onOpen,
  onError,
}: RecordingsProps) {
  const { items, totalCount } = library;
  const selection = useSelection(items);
  const player = useLibraryPlayer(
    items.map(({ id }) => id),
    onError,
  );
  const keys = useLibraryKeys(items, selection);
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
            player={player}
            isPlayerLocked={isPlayerLocked}
            onOpen={onOpen}
            onError={onError}
          />
          <KeyDialogs
            request={keys.request}
            onClose={keys.close}
            selection={selection}
            onError={onError}
          />
        </>
      )}
    </div>
  );
}
