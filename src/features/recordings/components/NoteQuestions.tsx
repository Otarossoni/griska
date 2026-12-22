import { ConfirmDialog } from "@/components/ui/ConfirmDialog";
import { useI18n } from "@/i18n/i18n";
import type { ObsidianNote } from "@/lib/use-obsidian-note";

/** What is asked before a note is written over another, or again. */
export function NoteQuestions({ note }: { note: ObsidianNote | undefined }) {
  const { t } = useI18n();
  const { replace, missing } = t.recording.obsidian;
  const question = note?.question;

  return (
    <>
      <ConfirmDialog
        isOpen={question?.kind === "replace"}
        onOpenChange={() => note?.onDismiss()}
        title={replace.title}
        description={
          question?.kind === "replace" && question.renames
            ? `${replace.description} ${replace.renames}`
            : replace.description
        }
        cancelLabel={t.common.cancel}
        confirmLabel={replace.confirm}
        onConfirm={() => note?.onConfirm()}
      />
      <ConfirmDialog
        isOpen={question?.kind === "missing"}
        onOpenChange={() => note?.onDismiss()}
        title={missing.title}
        description={missing.description}
        cancelLabel={t.common.cancel}
        confirmLabel={missing.confirm}
        confirmVariant="primary"
        onConfirm={() => note?.onConfirm()}
      />
    </>
  );
}
