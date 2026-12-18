import { SegmentedControl } from "@/components/ui/SegmentedControl";
import type { SelectOption } from "@/components/ui/Select";
import { Switch } from "@/components/ui/Switch";
import { useI18n } from "@/i18n/i18n";
import type { AudioFormat } from "@/lib/recording";
import type { Settings } from "@/lib/use-settings";
import { SettingRow, SettingsCard } from "./SettingsCard";

const formats: SelectOption<AudioFormat>[] = [
  { value: "flac", label: "FLAC" },
  { value: "wav", label: "WAV" },
];

type RecordingSettingsProps = {
  /** `undefined` while loading. */
  settings: Settings | undefined;
  save: (change: Partial<Settings>) => void;
};

export function RecordingSettings({ settings, save }: RecordingSettingsProps) {
  const texts = useI18n().t.settings;
  return (
    <SettingsCard>
      <SettingRow
        label={texts.format}
        help={settings && texts.formats[settings.audioFormat]}
      >
        <SegmentedControl
          label={texts.format}
          value={settings?.audioFormat}
          options={formats}
          onChange={(audioFormat) => save({ audioFormat })}
        />
      </SettingRow>
      <SettingRow
        label={texts.autoTranscribe}
        help={texts.autoTranscribeHelp}
      >
        <Switch
          label={texts.autoTranscribe}
          isOn={settings?.transcription === "automatic"}
          onChange={(isOn) => save({ transcription: isOn ? "automatic" : "manual" })}
          disabled={settings === undefined}
        />
      </SettingRow>
    </SettingsCard>
  );
}
