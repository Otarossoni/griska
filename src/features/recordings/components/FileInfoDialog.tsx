import * as Dialog from "@radix-ui/react-dialog";
import { EllipsisVertical } from "lucide-react";
import { Button } from "@/components/ui/Button";
import { useI18n } from "@/i18n/i18n";

type FileInfoDialogProps = { rows: [label: string, value: string][] };

/** The button and the dialog it opens. */
export function FileInfoDialog({ rows }: FileInfoDialogProps) {
  const { t } = useI18n();
  return (
    <Dialog.Root>
      <Dialog.Trigger asChild>
        <Button size="icon" aria-label={t.recording.fileDetails} title={t.recording.fileDetails}>
          <EllipsisVertical size={15} strokeWidth={1.75} aria-hidden="true" />
        </Button>
      </Dialog.Trigger>
      <Dialog.Portal>
        <Dialog.Overlay className="fixed inset-0 z-40 bg-overlay" />
        <Dialog.Content
          aria-describedby={undefined}
          className="fixed top-1/2 left-1/2 z-50 flex w-100 -translate-1/2 flex-col gap-3 rounded-xl border border-line-strong bg-menu p-5 shadow-menu"
        >
          <Dialog.Title className="text-xl font-semibold">{t.recording.fileDetails}</Dialog.Title>
          <dl>
            {rows.map(([label, value]) => (
              <div
                key={label}
                className="flex justify-between gap-4 border-t border-line-subtle py-2.25 text-sm first:border-t-0"
              >
                <dt className="text-muted">{label}</dt>
                <dd className="text-right break-all text-soft select-text">{value}</dd>
              </div>
            ))}
          </dl>
          <Dialog.Close asChild>
            <Button className="self-end">{t.common.close}</Button>
          </Dialog.Close>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
