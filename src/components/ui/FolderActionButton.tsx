import { invoke } from "@tauri-apps/api/core";
import type { LucideIcon } from "lucide-react";
import { useState, type ComponentProps } from "react";
import { Button } from "./Button";

type FolderActionButtonProps = Pick<ComponentProps<typeof Button>, "size"> & {
  /** Asks for a folder. Gives a text about the result, or null when no folder was chosen. */
  command: "export_recordings" | "back_up_recordings" | "import_backup";
  args?: Record<string, unknown>;
  icon: LucideIcon;
  texts: { start: string; running: string };
  /** Receives the result, which may arrive after this button is gone. */
  onNotice: (message: string) => void;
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
  const [isRunning, setIsRunning] = useState(false);

  async function start() {
    setIsRunning(true);
    try {
      const report = await invoke<string | null>(command, args);
      if (report) onNotice(report);
    } catch (error) {
      onNotice(String(error));
    } finally {
      setIsRunning(false);
    }
  }

  return (
    <Button size={size} disabled={isRunning} onClick={() => void start()}>
      <Icon size={14} strokeWidth={1.75} aria-hidden="true" />
      {isRunning ? texts.running : texts.start}
    </Button>
  );
}
