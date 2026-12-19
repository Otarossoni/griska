import { invoke } from "@tauri-apps/api/core";
import { FolderOpen } from "lucide-react";
import { useState } from "react";
import { Button } from "@/components/ui/Button";
import { FolderWarningDialog } from "@/components/ui/FolderWarningDialog";
import { ExportButton } from "@/features/recordings/components/ExportButton";
import { useI18n } from "@/i18n/i18n";
import { SettingRow, SettingsCard } from "./SettingsCard";

export function StorageSettings({ onError }: { onError: (message: string) => void }) {
  const [isWarning, setIsWarning] = useState(false);
  const { exportAll, recordingsFolder: texts } = useI18n().t.settings;

  const open = () =>
    invoke("open_recordings_folder").catch((error: unknown) => onError(String(error)));

  return (
    <SettingsCard>
      <SettingRow label={texts.label} help={texts.help}>
        <Button onClick={() => setIsWarning(true)}>
          <FolderOpen size={15} aria-hidden="true" />
          {texts.open}
        </Button>
      </SettingRow>
      <SettingRow label={exportAll.label} help={exportAll.help}>
        <ExportButton onNotice={onError} />
      </SettingRow>
      <FolderWarningDialog
        isOpen={isWarning}
        onOpenChange={setIsWarning}
        onConfirm={() => void open()}
      />
    </SettingsCard>
  );
}
