import { ConfirmDialog } from "@/components/ui/ConfirmDialog";
import { useI18n } from "@/i18n/i18n";
import type { Recorder } from "@/lib/use-recorder";

/** Shown only to who chose to confirm before stopping. */
export function StopDialog({ question }: { question: Recorder["stopQuestion"] }) {
  const texts = useI18n().t.window.stopRecording;
  return (
    <ConfirmDialog
      isOpen={question.isOpen}
      onOpenChange={(isOpen) => {
        if (!isOpen) question.cancel();
      }}
      title={texts.title}
      description={texts.description}
      cancelLabel={texts.cancel}
      confirmLabel={texts.confirm}
      onConfirm={question.confirm}
    />
  );
}
