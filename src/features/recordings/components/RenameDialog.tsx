import * as Dialog from "@radix-ui/react-dialog";
import { Button } from "@/components/ui/Button";
import { useI18n } from "@/i18n/i18n";

type RenameDialogProps = {
  isOpen: boolean;
  onOpenChange: (isOpen: boolean) => void;
  title: string;
  onRename: (title: string) => void;
};

/** Renames a recording without opening it. An empty name changes nothing. */
export function RenameDialog({ isOpen, onOpenChange, title, onRename }: RenameDialogProps) {
  const { t } = useI18n();
  return (
    <Dialog.Root open={isOpen} onOpenChange={onOpenChange}>
      <Dialog.Portal>
        <Dialog.Overlay className="fixed inset-0 z-40 bg-overlay" />
        <Dialog.Content
          aria-describedby={undefined}
          className="fixed top-1/2 left-1/2 z-50 w-100 -translate-1/2 rounded-xl border border-line-strong bg-menu p-5 shadow-menu"
        >
          <form
            className="flex flex-col gap-3"
            onSubmit={(event) => {
              event.preventDefault();
              const next = String(new FormData(event.currentTarget).get("title")).trim();
              if (next && next !== title) onRename(next);
              onOpenChange(false);
            }}
          >
            <Dialog.Title className="text-xl font-semibold">{t.recording.rename}</Dialog.Title>
            <input
              autoFocus
              name="title"
              aria-label={t.recording.name}
              maxLength={120}
              defaultValue={title}
              autoComplete="off"
              onFocus={(event) => event.target.select()}
              className="h-9 rounded-md border border-line-control bg-surface px-3 text-base outline-none focus:border-primary"
            />
            <div className="mt-1 flex justify-end gap-2">
              <Dialog.Close asChild>
                <Button>{t.common.cancel}</Button>
              </Dialog.Close>
              <Button type="submit" variant="primary">
                {t.recording.rename}
              </Button>
            </div>
          </form>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
