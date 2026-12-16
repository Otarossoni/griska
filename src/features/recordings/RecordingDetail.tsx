import { invoke } from "@tauri-apps/api/core";
import { ArrowLeft, Trash2 } from "lucide-react";
import { useState } from "react";
import { Button } from "@/components/ui/Button";
import { ConfirmDialog } from "@/components/ui/ConfirmDialog";
import { formatBytes } from "@/lib/format-bytes";
import { formatRecordedAt } from "@/lib/format-recorded-at";
import { recordingBadge, type Recording } from "@/lib/recording";
import { EditableTitle } from "./components/EditableTitle";
import { Player } from "./components/Player";

type RecordingDetailProps = {
  recording: Recording;
  isRecording: boolean;
  onBack: () => void;
  onError: (message: string) => void;
};

export function RecordingDetail({
  recording,
  isRecording,
  onBack,
  onError,
}: RecordingDetailProps) {
  const [isConfirming, setIsConfirming] = useState(false);
  const { id, title, state, warnings } = recording;
  const details = [
    formatRecordedAt(recording.recordedAt),
    recording.format.toUpperCase(),
    formatBytes(recording.sizeBytes),
    recordingBadge(recording),
  ];

  async function rename(next: string) {
    try {
      await invoke("rename_recording", { id, title: next });
    } catch (error) {
      onError(String(error));
    }
  }

  async function remove() {
    try {
      await invoke("delete_recording", { id });
      onBack();
    } catch (error) {
      onError(String(error));
    }
  }

  return (
    <div className="mx-auto flex max-w-content flex-col gap-4 px-5.5 pt-5 pb-7">
      <Button variant="ghost" size="xs" onClick={onBack} className="self-start">
        <ArrowLeft size={14} aria-hidden="true" />
        Voltar
      </Button>
      <div className="flex items-center gap-3">
        <EditableTitle key={title} title={title} onRename={(next) => void rename(next)} />
        <Button
          size="sm"
          onClick={() => setIsConfirming(true)}
          disabled={state === "converting"}
          title={state === "converting" ? "Aguarde o fim da conversão" : undefined}
        >
          <Trash2 size={14} aria-hidden="true" />
          Excluir
        </Button>
      </div>
      <p className="text-sm text-subtle">{details.filter(Boolean).join(" · ")}</p>
      {warnings.length > 0 && (
        <ul className="flex flex-col gap-1 text-md text-warning">
          {warnings.map((warning) => (
            <li key={warning}>{warning}</li>
          ))}
        </ul>
      )}
      {state !== "failed" && (
        <Player recording={recording} isLocked={isRecording} onError={onError} />
      )}
      <ConfirmDialog
        isOpen={isConfirming}
        onOpenChange={setIsConfirming}
        title="Excluir esta gravação?"
        description="O áudio será apagado deste computador. Não é possível desfazer."
        cancelLabel="Cancelar"
        confirmLabel="Excluir"
        onConfirm={() => void remove()}
      />
    </div>
  );
}
