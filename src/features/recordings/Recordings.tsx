import { Button } from "@/components/ui/Button";
import { RecordingCard } from "@/components/ui/RecordingCard";
import { formatBytes } from "@/lib/format-bytes";
import { formatRecordedAt } from "@/lib/format-recorded-at";
import type { Recorder } from "@/lib/use-recorder";
import { EmptyLibrary } from "./components/EmptyLibrary";
import { LibraryToolbar } from "./components/LibraryToolbar";
import { RecordingRow } from "./components/RecordingRow";
import type { Library } from "./use-library";

type RecordingsProps = {
  library: Library;
  recorder: Recorder;
  isLoading: boolean;
  onOpen: (id: string) => void;
};

function LibraryContent({ library, onOpen }: Pick<RecordingsProps, "library" | "onOpen">) {
  const { items, view, reset } = library;

  if (items.length === 0) {
    return (
      <div className="flex flex-col items-center gap-2 px-5 py-16 text-center">
        <p className="text-xl font-semibold">Nada encontrado</p>
        <p className="text-md text-muted">
          Nenhuma gravação corresponde à busca e aos filtros atuais.
        </p>
        <Button className="mt-2" onClick={reset}>
          Limpar busca e filtros
        </Button>
      </div>
    );
  }

  if (view === "list") {
    return (
      <ul className="overflow-hidden rounded-xl border border-line bg-surface-translucent">
        {items.map((recording) => (
          <RecordingRow key={recording.id} recording={recording} onOpen={onOpen} />
        ))}
      </ul>
    );
  }

  return (
    <ul className="grid grid-cols-[repeat(auto-fill,minmax(190px,1fr))] gap-x-3 gap-y-3.5">
      {items.map((recording) => (
        <li key={recording.id} className="flex flex-col gap-2">
          <RecordingCard recording={recording} onOpen={onOpen} />
          <div className="flex justify-between gap-2 px-0.5 text-xs text-subtle">
            <span>{formatRecordedAt(recording.recordedAt)}</span>
            <span>{formatBytes(recording.sizeBytes)}</span>
          </div>
        </li>
      ))}
    </ul>
  );
}

export function Recordings({ library, recorder, isLoading, onOpen }: RecordingsProps) {
  const { items, totalCount, totalBytes } = library;
  // Loading takes a few milliseconds; nothing is better than flashing an empty library.
  if (isLoading) return null;

  return (
    <div className="mx-auto flex max-w-content flex-col gap-4 px-5.5 pt-5 pb-7">
      {totalCount === 0 ? (
        <EmptyLibrary recorder={recorder} />
      ) : (
        <>
          <LibraryToolbar library={library} />
          <p className="text-sm text-subtle">
            {items.length} de {totalCount} {totalCount === 1 ? "gravação" : "gravações"} ·{" "}
            {formatBytes(totalBytes)}
          </p>
          <LibraryContent library={library} onOpen={onOpen} />
        </>
      )}
    </div>
  );
}
