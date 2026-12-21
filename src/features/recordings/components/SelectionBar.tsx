import { invoke } from "@tauri-apps/api/core";
import { FolderOutput, Trash2, X } from "lucide-react";
import { useState } from "react";
import { Button } from "@/components/ui/Button";
import { ConfirmDialog } from "@/components/ui/ConfirmDialog";
import { FolderActionButton } from "@/components/ui/FolderActionButton";
import { useI18n } from "@/i18n/i18n";
import { formatBytes } from "@/lib/format-bytes";
import type { Selection } from "../use-selection";
import type { Notify } from "@/lib/notices";

type SelectionBarProps = {
  selection: Selection;
  /** A problem, unless a copy says it worked. */
  onError: Notify;
};

/** Takes the place of the toolbar while there are selected recordings. */
export function SelectionBar({ selection, onError }: SelectionBarProps) {
  const [isConfirming, setIsConfirming] = useState(false);
  const { selected, selectableCount, selectAll, clear } = selection;
  const count = selected.length;
  const { t } = useI18n();
  const texts = t.recordings.selection;

  async function remove() {
    const ids = selected.map(({ id }) => id);
    clear();
    try {
      await invoke("delete_recordings", { ids });
    } catch (error) {
      onError(String(error));
    }
  }

  return (
    <div role="group" aria-label={texts.label} className="flex flex-wrap items-center gap-2">
      <Button
        variant="ghost"
        size="sm"
        aria-label={texts.cancel}
        title={texts.cancelHint}
        onClick={clear}
        className="px-2"
      >
        <X size={15} strokeWidth={1.75} aria-hidden="true" />
      </Button>
      <span aria-live="polite" className="text-md font-semibold">
        {texts.selected(count)}
      </span>
      <span className="text-sm text-subtle">
        {formatBytes(selected.reduce((total, { sizeBytes }) => total + sizeBytes, 0))}
      </span>
      <div className="ml-auto flex gap-2">
        <Button size="sm" onClick={selectAll} disabled={count === selectableCount}>
          {texts.selectAll(selectableCount)}
        </Button>
        <FolderActionButton
          size="sm"
          command="export_recordings"
          args={{ ids: selected.map(({ id }) => id) }}
          icon={FolderOutput}
          texts={t.recordings.export}
          onNotice={onError}
        />
        <Button variant="danger" size="sm" onClick={() => setIsConfirming(true)}>
          <Trash2 size={14} strokeWidth={1.75} aria-hidden="true" />
          {t.common.delete}
        </Button>
      </div>
      <ConfirmDialog
        isOpen={isConfirming}
        onOpenChange={setIsConfirming}
        title={texts.confirmTitle(count)}
        description={texts.confirmDescription}
        cancelLabel={t.common.cancel}
        confirmLabel={t.common.delete}
        onConfirm={() => void remove()}
      />
    </div>
  );
}
