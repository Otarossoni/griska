import { invoke } from "@tauri-apps/api/core";
import { FolderOutput } from "lucide-react";
import { useState, type ComponentProps } from "react";
import { Button } from "@/components/ui/Button";
import { useI18n } from "@/i18n/i18n";

type ExportButtonProps = Pick<ComponentProps<typeof Button>, "size" | "disabled"> & {
  /** All the recordings when missing. */
  ids?: string[];
  /** Receives the result too, which may arrive after this button is gone. */
  onNotice: (message: string) => void;
};

/** Asks for a folder and copies recordings to it. */
export function ExportButton({ ids, onNotice, disabled, size }: ExportButtonProps) {
  const [isExporting, setIsExporting] = useState(false);
  const texts = useI18n().t.recordings.export;

  async function start() {
    setIsExporting(true);
    try {
      const report = await invoke<string | null>("export_recordings", { ids });
      // Nothing to say when no folder was chosen.
      if (report) onNotice(report);
    } catch (error) {
      onNotice(String(error));
    } finally {
      setIsExporting(false);
    }
  }

  return (
    <Button size={size} disabled={disabled || isExporting} onClick={() => void start()}>
      <FolderOutput size={14} strokeWidth={1.75} aria-hidden="true" />
      {isExporting ? texts.running : texts.start}
    </Button>
  );
}
