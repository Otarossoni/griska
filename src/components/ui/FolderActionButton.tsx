import type { LucideIcon } from "lucide-react";
import type { ComponentProps } from "react";
import { useFolderAction, type FolderCommand } from "@/lib/use-folder-action";
import { Button } from "./Button";
import type { Notify } from "@/lib/notices";

type FolderActionButtonProps = Pick<ComponentProps<typeof Button>, "size"> & {
  command: FolderCommand;
  args?: Record<string, unknown>;
  icon: LucideIcon;
  texts: { start: string; running: string };
  /** Receives the result, which may arrive after this button is gone. */
  onNotice: Notify;
};

/** Copies recordings to or from a folder that the user chooses. */
export function FolderActionButton({
  command,
  args,
  icon: Icon,
  texts,
  onNotice,
  size,
}: FolderActionButtonProps) {
  const { isRunning, start } = useFolderAction(command, onNotice);
  return (
    <Button size={size} disabled={isRunning} onClick={() => start(args)}>
      <Icon size={14} strokeWidth={1.75} aria-hidden="true" />
      {isRunning ? texts.running : texts.start}
    </Button>
  );
}
