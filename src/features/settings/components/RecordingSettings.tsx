import { SegmentedControl } from "@/components/ui/SegmentedControl";
import type { SelectOption } from "@/components/ui/Select";
import { Switch } from "@/components/ui/Switch";
import type { AudioFormat } from "@/lib/recording";
import type { Settings } from "@/lib/use-settings";
import { SettingRow, SettingsCard } from "./SettingsCard";

const formats: SelectOption<AudioFormat>[] = [
  { value: "flac", label: "FLAC" },
  { value: "wav", label: "WAV" },
];

const formatDetails: Record<AudioFormat, string> = {
  flac: "Sem perdas e cerca de metade do tamanho de WAV.",
  wav: "Sem compressão; arquivos maiores, sem conversão ao parar.",
};

type RecordingSettingsProps = {
  /** `undefined` while loading. */
  settings: Settings | undefined;
  save: (change: Partial<Settings>) => void;
};

export function RecordingSettings({ settings, save }: RecordingSettingsProps) {
  return (
    <SettingsCard>
      <SettingRow
        label="Formato do arquivo"
        help={settings && formatDetails[settings.audioFormat]}
      >
        <SegmentedControl
          label="Formato do arquivo"
          value={settings?.audioFormat}
          options={formats}
          onChange={(audioFormat) => save({ audioFormat })}
        />
      </SettingRow>
      <SettingRow
        label="Transcrever automaticamente"
        help="Começa quando a gravação termina de ser salva."
      >
        <Switch
          label="Transcrever automaticamente"
          isOn={settings?.transcription === "automatic"}
          onChange={(isOn) => save({ transcription: isOn ? "automatic" : "manual" })}
          disabled={settings === undefined}
        />
      </SettingRow>
    </SettingsCard>
  );
}
