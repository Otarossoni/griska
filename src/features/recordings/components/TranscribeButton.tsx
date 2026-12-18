import { LoaderCircle } from "lucide-react";
import { Button } from "@/components/ui/Button";
import { useI18n } from "@/i18n/i18n";
import type { Messages } from "@/i18n/locales/pt-BR";
import type { TranscriptionStatus } from "@/lib/use-transcription";

function describe(status: TranscriptionStatus, texts: Messages["recording"]["transcribe"]): string {
  switch (status.phase) {
    case "none":
      return texts.start;
    case "waiting":
      return texts.waiting;
    case "downloading":
      return texts.downloading(Math.floor(status.progress * 100));
    case "transcribing":
      return texts.transcribing;
    case "done":
      return texts.show;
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
  const { t } = useI18n();
  const isDone = status.phase === "done";
  const isBusy = !isDone && status.phase !== "none";

  return (
    <Button
      variant="primary"
      disabled={isBusy || isConverting}
      title={isConverting ? t.common.waitForConversion : undefined}
      onClick={isDone ? onShow : onStart}
      className="tabular-nums"
    >
      {isBusy && (
        <LoaderCircle size={15} strokeWidth={2.2} aria-hidden="true" className="animate-spin" />
      )}
      {describe(status, t.recording.transcribe)}
    </Button>
  );
}
