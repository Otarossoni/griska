import { invoke } from "@tauri-apps/api/core";
import { Archive, ArchiveRestore, FolderOpen, FolderOutput } from "lucide-react";
import { useState } from "react";
import { Button } from "@/components/ui/Button";
import { FolderActionButton } from "@/components/ui/FolderActionButton";
import { FolderWarningDialog } from "@/components/ui/FolderWarningDialog";
import { useI18n } from "@/i18n/i18n";
import { SettingRow, SettingsCard } from "./SettingsCard";
import type { Notify } from "@/lib/notices";

export function StorageSettings({ onError }: { onError: Notify }) {
  const [isWarning, setIsWarning] = useState(false);
  const { t } = useI18n();
  const { backup, importBackup, exportAll, recordingsFolder: texts } = t.settings;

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
        <FolderActionButton
          command="export_recordings"
          icon={FolderOutput}
          texts={t.recordings.export}
          onNotice={onError}
        />
      </SettingRow>
      <SettingRow label={backup.label} help={backup.help}>
        <FolderActionButton
          command="back_up_recordings"
          icon={Archive}
          texts={backup}
          onNotice={onError}
        />
      </SettingRow>
      <SettingRow label={importBackup.label} help={importBackup.help}>
        <FolderActionButton
          command="import_backup"
          icon={ArchiveRestore}
          texts={importBackup}
          onNotice={onError}
        />
      </SettingRow>
      <FolderWarningDialog
        isOpen={isWarning}
        onOpenChange={setIsWarning}
        onConfirm={() => void open()}
      />
    </SettingsCard>
  );
}
