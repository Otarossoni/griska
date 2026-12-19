import { ConfirmDialog } from "@/components/ui/ConfirmDialog";
import { useI18n } from "@/i18n/i18n";
import type { Recorder } from "@/lib/use-recorder";

/** Always shown before discarding, which cannot be undone. */
export function DiscardDialog({ question }: { question: Recorder["discardQuestion"] }) {
  const { t } = useI18n();
  const texts = t.window.discardRecording;
  return (
    <ConfirmDialog
      isOpen={question.isOpen}
      onOpenChange={(isOpen) => {
        if (!isOpen) question.cancel();
      }}
      title={texts.title}
      description={texts.description}
      cancelLabel={t.common.cancel}
      confirmLabel={texts.confirm}
      onConfirm={question.confirm}
    />
  );
}
