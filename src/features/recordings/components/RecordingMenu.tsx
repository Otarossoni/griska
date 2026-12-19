import * as DropdownMenu from "@radix-ui/react-dropdown-menu";
import {
  EllipsisVertical,
  FolderOpen,
  FolderOutput,
  LoaderCircle,
  Trash2,
  type LucideIcon,
} from "lucide-react";
import { Button } from "@/components/ui/Button";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import { useFolderAction } from "@/lib/use-folder-action";

type RecordingMenuProps = {
  id: string;
  /** Its files are not final yet, and can be neither copied nor deleted. */
  isConverting: boolean;
  onOpenFolder: () => void;
  onDelete: () => void;
  onNotice: (message: string) => void;
};

/** The less common actions of a recording. */
export function RecordingMenu({
  id,
  isConverting,
  onOpenFolder,
  onDelete,
  onNotice,
}: RecordingMenuProps) {
  const { t } = useI18n();
  const { isRunning, start } = useFolderAction("export_recordings", onNotice);
  const waitHint = isConverting ? t.common.waitForConversion : undefined;
  const label = isRunning ? t.recordings.export.running : t.recording.moreActions;
  const TriggerIcon = isRunning ? LoaderCircle : EllipsisVertical;

  return (
    <DropdownMenu.Root modal={false}>
      <DropdownMenu.Trigger asChild>
        <Button size="icon" aria-label={label} title={label}>
          <TriggerIcon
            size={15}
            strokeWidth={1.75}
            aria-hidden="true"
            className={cn(isRunning && "animate-spin")}
          />
        </Button>
      </DropdownMenu.Trigger>
      <DropdownMenu.Portal>
        <DropdownMenu.Content
          align="end"
          sideOffset={6}
          collisionPadding={12}
          className="z-40 flex min-w-44 flex-col rounded-xl border border-line-strong bg-menu p-1.25 shadow-menu"
        >
          <MenuItem icon={FolderOpen} label={t.recording.openFolder} onSelect={onOpenFolder} />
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
            hint={waitHint}
            disabled={isConverting}
            onSelect={onDelete}
            className="text-record-soft data-highlighted:text-record-soft"
          />
        </DropdownMenu.Content>
      </DropdownMenu.Portal>
    </DropdownMenu.Root>
  );
}

type MenuItemProps = {
  icon: LucideIcon;
  label: string;
  /** Why it is disabled. */
  hint?: string;
  disabled?: boolean;
  onSelect: () => void;
  className?: string;
};

function MenuItem({ icon: Icon, label, hint, disabled, onSelect, className }: MenuItemProps) {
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
    </DropdownMenu.Item>
  );
}
