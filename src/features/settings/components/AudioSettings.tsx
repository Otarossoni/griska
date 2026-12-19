import { ChevronDown } from "lucide-react";
import { DeviceMenu } from "@/components/ui/DeviceMenu";
import { selectTriggerClass } from "@/components/ui/Select";
import { Switch } from "@/components/ui/Switch";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import type { AudioSource, AudioSources } from "@/lib/use-audio-sources";
import type { Settings } from "@/lib/use-settings";
import { DeviceTest } from "./DeviceTest";
import { SettingRow, SettingsCard } from "./SettingsCard";

type DeviceSelectProps = {
  /** Read by screen readers, since the visible label is elsewhere. */
  label: string;
  source: AudioSource;
  isLocked: boolean;
};

/** Picks the default, which the sidebar and the home use until another is chosen there. */
function DeviceSelect({ label, source, isLocked }: DeviceSelectProps) {
  const { t } = useI18n();
  const { selected, isLoading, isFollowingDefault } = source;
  const name = selected
    ? isFollowingDefault
      ? t.sidebar.systemDefault(selected.name)
      : selected.name
    : isLoading
      ? t.common.searching
      : t.sidebar.noDevice;

  return (
    <DeviceMenu source={source} isLocked={isLocked}>
      <button
        type="button"
        title={name}
        aria-label={`${label}: ${name}`}
        className={cn(selectTriggerClass, "w-72 max-w-full")}
      >
        <span className="truncate">{name}</span>
        <ChevronDown size={13} strokeWidth={2} className="shrink-0 text-muted" aria-hidden="true" />
      </button>
    </DeviceMenu>
  );
}

/** The help of a device, and a warning while another one takes its place. */
function DeviceHelp({ source, help }: { source: AudioSource; help?: string }) {
  const texts = useI18n().t.settings;
  return (
    <>
      {help}
      {source.isReplacingSaved && !source.isOff && (
        <span className="block text-warning">{texts.deviceMissing}</span>
      )}
    </>
  );
}

type AudioSettingsProps = {
  /** `undefined` while loading. */
  settings: Settings | undefined;
  save: (change: Partial<Settings>) => void;
  defaultSources: AudioSources;
  isRecording: boolean;
  isDictating: boolean;
  onError: (message: string) => void;
};

export function AudioSettings({
  settings,
  save,
  defaultSources,
  isRecording,
  isDictating,
  onError,
}: AudioSettingsProps) {
  const texts = useI18n().t.settings;
  return (
    <>
      <SettingsCard>
        <SettingRow
          label={texts.microphone}
          help={<DeviceHelp source={defaultSources.microphone} />}
        >
          <DeviceSelect
            label={texts.microphone}
            source={defaultSources.microphone}
            isLocked={isRecording || isDictating}
          />
        </SettingRow>
        <SettingRow
          label={texts.output}
          help={<DeviceHelp source={defaultSources.system} help={texts.outputHelp} />}
        >
          <DeviceSelect label={texts.output} source={defaultSources.system} isLocked={isRecording} />
        </SettingRow>
        <SettingRow label={texts.captureSystem} help={texts.captureSystemHelp}>
          <Switch
            label={texts.captureSystem}
            isOn={settings?.captureSystem ?? true}
            onChange={(captureSystem) => save({ captureSystem })}
            disabled={settings === undefined || isRecording}
          />
        </SettingRow>
      </SettingsCard>
      <DeviceTest
        audioSources={defaultSources}
        isLocked={isRecording || isDictating}
        onError={onError}
      />
    </>
  );
}
