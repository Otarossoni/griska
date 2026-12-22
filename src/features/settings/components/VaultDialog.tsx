import * as Dialog from "@radix-ui/react-dialog";
import { invoke } from "@tauri-apps/api/core";
import { Check, ChevronRight, Cloud, Folder, FolderSearch, X } from "lucide-react";
import { useEffect, useState } from "react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import { splitPath } from "@/lib/split-path";

type VaultDialogProps = {
  isOpen: boolean;
  onOpenChange: (isOpen: boolean) => void;
  /** The one that is connected. */
  current: string | null | undefined;
  onPick: (path: string) => void;
  /** To look for the folder. */
  onChoose: () => void;
};

const rowClass =
  "group flex w-full items-center gap-3 rounded-lg border px-3 py-2.5 text-left transition-colors duration-120";

/** Lists the vaults that Obsidian has in this computer, to pick one or look for another. */
export function VaultDialog({ isOpen, onOpenChange, current, onPick, onChoose }: VaultDialogProps) {
  const { t } = useI18n();
  const texts = t.settings.obsidian;
  /** `undefined` while looking. */
  const [vaults, setVaults] = useState<string[]>();

  // Each time, because Obsidian may have created one meanwhile.
  useEffect(() => {
    if (!isOpen) return;
    invoke<string[]>("list_obsidian_vaults").then(setVaults, () => setVaults([]));
  }, [isOpen]);

  function pick(path: string) {
    onOpenChange(false);
    if (path !== current) onPick(path);
  }

  return (
    <Dialog.Root open={isOpen} onOpenChange={onOpenChange}>
      <Dialog.Portal>
        <Dialog.Overlay className="fixed inset-0 z-40 bg-overlay" />
        <Dialog.Content className="fixed top-1/2 left-1/2 z-50 flex max-h-[80vh] w-115 max-w-[calc(100vw-2rem)] -translate-1/2 flex-col rounded-xl border border-line-strong bg-menu shadow-menu">
          <div className="flex items-start justify-between gap-4 px-5 pt-5 pb-4">
            <div className="flex flex-col gap-1">
              <Dialog.Title className="text-xl font-semibold">{texts.pickTitle}</Dialog.Title>
              <Dialog.Description className="text-md leading-[1.5] text-muted">
                {vaults?.length === 0 ? texts.noneFound : texts.pickHelp}
              </Dialog.Description>
            </div>
            <Dialog.Close
              aria-label={t.common.close}
              className="-mt-1 -mr-1.5 grid size-7 shrink-0 place-items-center rounded-md text-muted transition-colors duration-120 hover:bg-surface-hover hover:text-foreground"
            >
              <X size={16} strokeWidth={1.75} aria-hidden="true" />
            </Dialog.Close>
          </div>
          <div className="flex min-h-0 flex-col gap-2 overflow-y-auto px-5 pb-4">
            {vaults?.map((path) => {
              const { name, parent } = splitPath(path);
              const isCurrent = path === current;
              return (
                <button
                  key={path}
                  type="button"
                  aria-label={path}
                  aria-current={isCurrent || undefined}
                  title={path}
                  onClick={() => pick(path)}
                  className={cn(
                    rowClass,
                    isCurrent
                      ? "border-primary/50 bg-primary/8"
                      : "border-line-control bg-surface hover:border-line-control-hover hover:bg-surface-hover",
                  )}
                >
                  <span className="grid size-8.5 shrink-0 place-items-center rounded-md bg-surface-active text-soft">
                    <Folder size={17} strokeWidth={1.75} aria-hidden="true" />
                  </span>
                  <span className="flex min-w-0 flex-1 flex-col gap-0.5">
                    <span className="truncate text-base font-semibold">{name}</span>
                    <span className="truncate text-xs text-muted">{parent}</span>
                  </span>
                  {isCurrent ? (
                    <Check size={16} strokeWidth={2} aria-hidden="true" className="text-primary" />
                  ) : (
                    <ChevronRight
                      size={16}
                      strokeWidth={1.75}
                      aria-hidden="true"
                      className="text-faint group-hover:text-foreground"
                    />
                  )}
                </button>
              );
            })}
            <button
              type="button"
              disabled={!vaults}
              onClick={() => {
                onOpenChange(false);
                onChoose();
              }}
              className={cn(
                rowClass,
                "border-dashed border-line-control text-soft hover:border-line-control-hover hover:bg-surface-hover hover:text-foreground disabled:opacity-50",
              )}
            >
              <span className="grid size-8.5 shrink-0 place-items-center">
                <FolderSearch size={17} strokeWidth={1.75} aria-hidden="true" />
              </span>
              <span className="text-md font-medium">{texts.other}</span>
            </button>
          </div>
          <p className="flex items-center gap-2.5 border-t border-line px-5 py-3.5 text-sm leading-[1.45] text-muted">
            <Cloud size={15} strokeWidth={1.75} aria-hidden="true" className="shrink-0" />
            {texts.cloudHelp}
          </p>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
