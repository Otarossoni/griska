import { invoke } from "@tauri-apps/api/core";
import { Trash2 } from "lucide-react";
import { useMemo, useState } from "react";
import { Button } from "@/components/ui/Button";
import { ConfirmDialog } from "@/components/ui/ConfirmDialog";
import { Waveform } from "@/components/ui/Waveform";
import { formatBytes } from "@/lib/format-bytes";
import { formatDuration } from "@/lib/format-duration";
import { formatFullDate } from "@/lib/format-recorded-at";
import { recordingBadge, recordingTone, type Recording } from "@/lib/recording";
import { usePlayer } from "@/lib/use-player";
import { useWaveforms } from "@/lib/use-waveforms";
import { EditableTitle } from "./components/EditableTitle";
import { FileInfo } from "./components/FileInfo";
import { Player } from "./components/Player";
import { TrackList } from "./components/TrackList";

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
  const isConverting = state === "converting";
  const badge = recordingBadge(recording);
  const player = usePlayer(id, onError);
  const waveforms = useWaveforms(id);
  const mixedLevels = useMemo(() => {
    const tracks = Object.values(waveforms ?? {});
    return tracks[0]?.map((_, bar) => Math.max(...tracks.map((levels) => levels[bar] ?? 0)));
  }, [waveforms]);

  async function openFolder() {
    try {
      await invoke("open_recording_folder", { id });
    } catch (error) {
      onError(String(error));
    }
  }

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

  const formatLabel = `${recording.format.toUpperCase()} · 48 kHz, 16 bits`;
  const facts = [
    ["Duração", formatDuration(recording.durationSeconds)],
    ["Tamanho", formatBytes(recording.sizeBytes)],
    ["Formato", formatLabel],
  ];

  return (
    <div className="mx-auto flex max-w-content flex-col gap-3.5 px-5.5 pt-5 pb-7">
      <section className="flex flex-wrap items-end gap-5">
        <div
          data-tone={recordingTone(id)}
          className="cover-gradient relative size-37.5 shrink-0 overflow-hidden rounded-xl border border-line-strong"
        >
          <div className="cover-dots absolute inset-0" />
          <Waveform
            levels={recording.waveform}
            className="absolute top-[30%] left-[14%] h-[40%] w-[72%] text-(--tone-highlight)"
          />
        </div>
        <div className="flex min-w-0 shrink grow basis-100 flex-col gap-2.5 pb-1">
          <span className="flex items-center gap-2 text-xs text-subtle">
            {formatFullDate(recording.recordedAt)}
            {badge && (
              <span className="rounded-sm border border-line-strong px-1.5 py-0.5 text-2xs text-soft">
                {badge}
              </span>
            )}
          </span>
          <EditableTitle key={title} title={title} onRename={(next) => void rename(next)} />
          <div className="flex flex-wrap gap-x-4.5 gap-y-1.5 text-sm text-muted">
            {facts.map(([label, value]) => (
              <span key={label}>
                {label} <span className="text-foreground">{value}</span>
              </span>
            ))}
          </div>
        </div>
        <div className="flex gap-2 pb-1">
          <Button onClick={() => void openFolder()}>Abrir pasta</Button>
          <Button
            size="icon"
            aria-label="Excluir gravação"
            title={isConverting ? "Aguarde o fim da conversão" : "Excluir gravação"}
            onClick={() => setIsConfirming(true)}
            disabled={isConverting}
            className="text-record-soft"
          >
            <Trash2 size={15} strokeWidth={1.75} aria-hidden="true" />
          </Button>
        </div>
      </section>
      {warnings.length > 0 && (
        <ul className="flex flex-col gap-1 text-md text-warning">
          {warnings.map((warning) => (
            <li key={warning}>{warning}</li>
          ))}
        </ul>
      )}
      {state !== "failed" && (
        <Player
          player={player}
          levels={mixedLevels ?? recording.waveform}
          durationSeconds={recording.durationSeconds}
          isLocked={isRecording}
        />
      )}
      <div className="flex flex-wrap items-start gap-3.5">
        {state !== "failed" && (
          <TrackList
            tracks={recording.tracks}
            player={player}
            waveforms={waveforms}
            isLocked={isRecording}
          />
        )}
        <FileInfo
          rows={[
            ["Local", `recordings/${id}`],
            ["Formato", formatLabel],
            ["Canais", recording.tracks.length === 1 ? "1 faixa · mono" : "2 faixas · mono"],
            ["Tamanho", formatBytes(recording.sizeBytes)],
            ["Criada em", formatFullDate(recording.recordedAt)],
          ]}
        />
      </div>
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
