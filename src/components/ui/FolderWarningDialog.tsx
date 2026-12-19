import { ConfirmDialog } from "@/components/ui/ConfirmDialog";
import { useI18n } from "@/i18n/i18n";

type FolderWarningDialogProps = {
  isOpen: boolean;
  onOpenChange: (isOpen: boolean) => void;
  onConfirm: () => void;
};

/** Shown before any folder of recordings opens outside the app, where changes can damage them. */
export function FolderWarningDialog(props: FolderWarningDialogProps) {
  const { t } = useI18n();
  const texts = t.settings.recordingsFolder;
  return (
    <ConfirmDialog
      {...props}
      title={texts.warning.title}
      description={texts.warning.description}
      cancelLabel={t.common.cancel}
      confirmLabel={texts.open}
      confirmVariant="primary"
    />
  );
}
