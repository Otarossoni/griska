import { LoaderCircle } from "lucide-react";
import { Button } from "@/components/ui/Button";
import type { TranscriptionStatus } from "@/lib/use-transcription";

function describe(status: TranscriptionStatus): string {
  switch (status.phase) {
    case "none":
      return "Transcrever";
    case "waiting":
      return "Aguardando";
    case "downloading":
      return `Baixando modelo ${Math.floor(status.progress * 100)}%`;
    case "transcribing":
      return "Transcrevendo";
    case "done":
      return "Ver Transcrição";
  }
}

type TranscribeButtonProps = {
  status: TranscriptionStatus;
  /** Whether the audio is still being saved. */
  isConverting: boolean;
  onStart: () => void;
  onShow: () => void;
};

/** Starts the transcription, shows its progress and then leads to the text. */
export function TranscribeButton({
  status,
  isConverting,
  onStart,
  onShow,
}: TranscribeButtonProps) {
  const isDone = status.phase === "done";
  const isBusy = !isDone && status.phase !== "none";

  return (
    <Button
      variant="primary"
      disabled={isBusy || isConverting}
      title={isConverting ? "Aguarde o fim da conversão" : undefined}
      onClick={isDone ? onShow : onStart}
      className="tabular-nums"
    >
      {isBusy && (
        <LoaderCircle size={15} strokeWidth={2.2} aria-hidden="true" className="animate-spin" />
      )}
      {describe(status)}
    </Button>
  );
}
