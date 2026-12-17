import { invoke } from "@tauri-apps/api/core";
import { Trash2, X } from "lucide-react";
import { useState } from "react";
import { Button } from "@/components/ui/Button";
import { ConfirmDialog } from "@/components/ui/ConfirmDialog";
import { formatBytes } from "@/lib/format-bytes";
import type { Selection } from "../use-selection";

type SelectionBarProps = {
  selection: Selection;
  onError: (message: string) => void;
};

/** Takes the place of the toolbar while there are selected recordings. */
export function SelectionBar({ selection, onError }: SelectionBarProps) {
  const [isConfirming, setIsConfirming] = useState(false);
  const { selected, selectableCount, selectAll, clear } = selection;
  const count = selected.length;
  const isSingle = count === 1;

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
    <div role="group" aria-label="Seleção" className="flex flex-wrap items-center gap-2">
      <Button
        variant="ghost"
        size="sm"
        aria-label="Cancelar seleção"
        title="Cancelar seleção (Esc)"
        onClick={clear}
        className="px-2"
      >
        <X size={15} strokeWidth={1.75} aria-hidden="true" />
      </Button>
      <span aria-live="polite" className="text-md font-semibold">
        {count} {isSingle ? "selecionada" : "selecionadas"}
      </span>
      <span className="text-sm text-subtle">
        {formatBytes(selected.reduce((total, { sizeBytes }) => total + sizeBytes, 0))}
      </span>
      <div className="ml-auto flex gap-2">
        <Button size="sm" onClick={selectAll} disabled={count === selectableCount}>
          Selecionar todas ({selectableCount})
        </Button>
        <Button variant="danger" size="sm" onClick={() => setIsConfirming(true)}>
          <Trash2 size={14} strokeWidth={1.75} aria-hidden="true" />
          Excluir
        </Button>
      </div>
      <ConfirmDialog
        isOpen={isConfirming}
        onOpenChange={setIsConfirming}
        title={isSingle ? "Excluir esta gravação?" : `Excluir ${count} gravações?`}
        description="O áudio e a transcrição serão apagados deste computador. Não é possível desfazer."
        cancelLabel="Cancelar"
        confirmLabel="Excluir"
        onConfirm={() => void remove()}
      />
    </div>
  );
}
