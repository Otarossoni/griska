import * as DropdownMenu from "@radix-ui/react-dropdown-menu";
import { invoke } from "@tauri-apps/api/core";
import {
  EllipsisVertical,
  FolderOpen,
  FolderOutput,
  LoaderCircle,
  Pencil,
  Trash2,
  type LucideIcon,
} from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { Button } from "@/components/ui/Button";
import { ConfirmDialog } from "@/components/ui/ConfirmDialog";
import { FolderWarningDialog } from "@/components/ui/FolderWarningDialog";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import { isNewRequest, RECORDING_KEYS } from "@/lib/key-target";
import type { Recording } from "@/lib/recording";
import { useFolderAction } from "@/lib/use-folder-action";
import { RenameDialog } from "./RenameDialog";
import type { Notify } from "@/lib/notices";

type RecordingMenuProps = {
  recording: Recording;
  /** Where the name cannot be edited in place. */
  canRename?: boolean;
  onDeleted?: () => void;
  /** Each time it grows, Del was pressed, and the menu asks whether to delete. */
  deleteRequests?: number;
  /** Shows F2 and Del next to their actions, where the screen handles them. */
  showsKeys?: boolean;
  onNotice: Notify;
  /** The side of the button where the menu begins. */
  align?: "start" | "end";
  /** Makes a small button, to go over a card or in a row. Says where and how it looks. */
  className?: string;
};

/** The less common actions of a recording, with the questions that they ask. */
export function RecordingMenu({
  recording: { id, title, state },
  canRename = false,
  onDeleted,
  deleteRequests = 0,
  showsKeys = false,
  onNotice,
  align = "end",
  className,
}: RecordingMenuProps) {
  const { t } = useI18n();
  const [question, setQuestion] = useState<"rename" | "folder" | "delete">();
  const { isRunning, start } = useFolderAction("export_recordings", onNotice);
  /** Its files are not final yet, and can be neither copied nor deleted. */
  const isConverting = state === "converting";
  const waitHint = isConverting ? t.common.waitForConversion : undefined;
  const label = isRunning ? t.recordings.export.running : t.recording.moreActions;
  const TriggerIcon = isRunning ? LoaderCircle : EllipsisVertical;
  const icon = (
    <TriggerIcon
      size={15}
      strokeWidth={1.75}
      aria-hidden="true"
      className={cn(isRunning && "animate-spin")}
    />
  );

  /** Returns whether it worked. */
  async function run(command: string, args: Record<string, unknown>): Promise<boolean> {
    try {
      await invoke(command, args);
      return true;
    } catch (error) {
      onNotice(String(error));
      return false;
    }
  }

  async function remove() {
    if (await run("delete_recordings", { ids: [id] })) onDeleted?.();
  }

  const handledDeletes = useRef(deleteRequests);
  useEffect(() => {
    if (isNewRequest(handledDeletes, deleteRequests) && !isConverting) setQuestion("delete");
  }, [deleteRequests, isConverting]);

  const closeQuestion = () => setQuestion(undefined);

  return (
    <>
      <DropdownMenu.Root modal={false}>
        <DropdownMenu.Trigger asChild>
          {className ? (
            <button
              type="button"
              aria-label={label}
              title={label}
              className={cn(
                "grid size-6 place-items-center rounded-sm transition duration-120",
                isRunning && "opacity-100!",
                className,
              )}
            >
              {icon}
            </button>
          ) : (
            <Button size="icon" aria-label={label} title={label}>
              {icon}
            </Button>
          )}
        </DropdownMenu.Trigger>
        <DropdownMenu.Portal>
          <DropdownMenu.Content
            align={align}
            sideOffset={6}
            collisionPadding={12}
            className="z-40 flex min-w-44 flex-col rounded-xl border border-line-strong bg-menu p-1.25 shadow-menu"
          >
            {canRename && (
              <MenuItem
                icon={Pencil}
                label={t.recording.rename}
                shortcut={showsKeys ? RECORDING_KEYS.rename : undefined}
                onSelect={() => setQuestion("rename")}
              />
            )}
            <MenuItem
              icon={FolderOpen}
              label={t.recording.openFolder}
              onSelect={() => setQuestion("folder")}
            />
            <MenuItem
              icon={FolderOutput}
              label={isRunning ? t.recordings.export.running : t.recordings.export.start}
              hint={waitHint}
              disabled={isConverting || isRunning}
              onSelect={() => start({ ids: [id] })}
            />
            <DropdownMenu.Separator className="mx-1 my-1.25 h-px bg-line-subtle" />
            <MenuItem
              icon={Trash2}
              label={t.common.delete}
              shortcut={showsKeys ? RECORDING_KEYS.delete : undefined}
              hint={waitHint}
              disabled={isConverting}
              onSelect={() => setQuestion("delete")}
              className="text-record-soft data-highlighted:text-record-soft"
            />
          </DropdownMenu.Content>
        </DropdownMenu.Portal>
      </DropdownMenu.Root>
      <RenameDialog
        isOpen={question === "rename"}
        onOpenChange={closeQuestion}
        title={title}
        onRename={(next) => void run("rename_recording", { id, title: next })}
      />
      <FolderWarningDialog
        isOpen={question === "folder"}
        onOpenChange={closeQuestion}
        onConfirm={() => void run("open_recording_folder", { id })}
      />
      <ConfirmDialog
        isOpen={question === "delete"}
        onOpenChange={closeQuestion}
        title={t.recording.confirmDelete.title}
        description={t.recording.confirmDelete.description}
        cancelLabel={t.common.cancel}
        confirmLabel={t.common.delete}
        onConfirm={() => void remove()}
      />
    </>
  );
}

type MenuItemProps = {
  icon: LucideIcon;
  label: string;
  /** The key that does the same in the library. */
  shortcut?: string;
  /** Why it is disabled. */
  hint?: string;
  disabled?: boolean;
  onSelect: () => void;
  className?: string;
};

function MenuItem({
  icon: Icon,
  label,
  shortcut,
  hint,
  disabled,
  onSelect,
  className,
}: MenuItemProps) {
  return (
    <DropdownMenu.Item
      disabled={disabled}
      title={hint}
      onSelect={onSelect}
      className={cn(
        "flex h-8.5 items-center gap-2.5 rounded-md px-2.5 text-md text-soft outline-none data-disabled:opacity-40 data-highlighted:bg-surface-hover data-highlighted:text-foreground",
        className,
      )}
    >
      <Icon size={15} strokeWidth={1.75} aria-hidden="true" className="shrink-0" />
      {label}
      {shortcut && (
        <kbd aria-hidden="true" className="ml-auto pl-4 font-sans text-2xs text-faint">
          {shortcut}
        </kbd>
      )}
    </DropdownMenu.Item>
  );
}
