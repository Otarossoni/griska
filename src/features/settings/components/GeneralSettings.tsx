import { Select, type SelectOption } from "@/components/ui/Select";
import { Switch } from "@/components/ui/Switch";
import { useI18n } from "@/i18n/i18n";
import { isLanguage, languageNames, languages } from "@/i18n/languages";
import type { ClockChoice } from "@/lib/clock";
import type { Theme } from "@/lib/theme";
import { usePillSupport } from "@/lib/use-pill-support";
import type { CloseAction, PillMode, PillPosition, Settings } from "@/lib/use-settings";
import { useStartup } from "@/lib/use-startup";
import { SettingRow, SettingsCard } from "./SettingsCard";
import { ShortcutSettings } from "./ShortcutSettings";

/** Stands for `null` in the language setting, since an option needs a text value. */
const FOLLOW_SYSTEM = "system";

type GeneralSettingsProps = {
  /** `undefined` while loading. */
  settings: Settings | undefined;
  save: (change: Partial<Settings>) => void;
  onError: (message: string) => void;
};

export function GeneralSettings({ settings, save, onError }: GeneralSettingsProps) {
  const { startup, setStartup } = useStartup(onError);
  const texts = useI18n().t.settings;
  const isPillSupported = usePillSupport();
  const hasTray = settings?.tray ?? true;
  const languageOptions: SelectOption<string>[] = [
    { value: FOLLOW_SYSTEM, label: texts.followSystem },
    ...languages.map((language) => ({ value: language, label: languageNames[language] })),
  ];
  const clocks: SelectOption<ClockChoice>[] = [
    { value: "system", label: texts.clocks.system },
    { value: "12h", label: texts.clocks["12h"] },
    { value: "24h", label: texts.clocks["24h"] },
  ];
  const themes: SelectOption<Theme>[] = [
    { value: "system", label: texts.themes.system },
    { value: "dark", label: texts.themes.dark },
    { value: "light", label: texts.themes.light },
    { value: "obsidian", label: texts.themes.obsidian },
    { value: "graphite", label: texts.themes.graphite },
  ];
  const closeActions: SelectOption<CloseAction>[] = [
    { value: "tray", label: texts.closeActions.tray, disabled: !hasTray },
    { value: "quit", label: texts.closeActions.quit },
    { value: "ask", label: texts.closeActions.ask, disabled: !hasTray },
  ];

  const pillModes = (["always", "busy", "off"] as const).map(
    (value): SelectOption<PillMode> => ({ value, label: texts.pillModes[value] }),
  );
  const hasPill = isPillSupported && settings !== undefined && settings.pillMode !== "off";
  const pillPositions = (
    [
      "right",
      "left",
      "bottom-right",
      "bottom",
      "bottom-left",
      "top-right",
      "top",
      "top-left",
    ] as const
  ).map((value): SelectOption<PillPosition> => ({ value, label: texts.pillPositions[value] }));

  function setTray(tray: boolean) {
    // Without the icon, a hidden window could not be brought back.
    save(tray ? { tray } : { tray, onClose: "quit" });
  }

  return (
    <SettingsCard>
      <SettingRow label={texts.language} help={texts.languageHelp}>
        <Select
          label={texts.language}
          value={settings && (settings.language ?? FOLLOW_SYSTEM)}
          options={languageOptions}
          onChange={(value) => save({ language: isLanguage(value) ? value : null })}
          disabled={settings === undefined}
        />
      </SettingRow>
      <SettingRow label={texts.clock} help={texts.clockHelp}>
        <Select
          label={texts.clock}
          value={settings?.clock}
          options={clocks}
          onChange={(clock) => save({ clock })}
          disabled={settings === undefined}
        />
      </SettingRow>
      <SettingRow label={texts.theme} help={texts.themeHelp}>
        <Select
          label={texts.theme}
          value={settings?.theme}
          options={themes}
          onChange={(theme) => save({ theme })}
          disabled={settings === undefined}
        />
      </SettingRow>
      <SettingRow label={texts.startup} help={texts.startupHelp}>
        <Switch
          label={texts.startup}
          isOn={startup ?? false}
          onChange={setStartup}
          disabled={startup === undefined || startup === null}
        />
      </SettingRow>
      <SettingRow label={texts.tray} help={texts.trayHelp}>
        <Switch
          label={texts.tray}
          isOn={hasTray}
          onChange={setTray}
          disabled={settings === undefined}
        />
      </SettingRow>
      <SettingRow label={texts.onClose} help={hasTray ? undefined : texts.onCloseWithoutTray}>
        <Select
          label={texts.onClose}
          value={settings?.onClose}
          options={closeActions}
          onChange={(onClose) => save({ onClose })}
          disabled={!hasTray || settings === undefined}
        />
      </SettingRow>
      <SettingRow
        label={texts.pill}
        help={isPillSupported === false ? texts.pillUnsupported : texts.pillHelp}
      >
        <Select
          label={texts.pill}
          value={isPillSupported === false ? "off" : settings?.pillMode}
          options={pillModes}
          onChange={(pillMode) => save({ pillMode })}
          disabled={!isPillSupported || settings === undefined}
        />
      </SettingRow>
      {hasPill && (
        <SettingRow label={texts.pillPosition}>
          <Select
            label={texts.pillPosition}
            value={settings.pillPosition}
            options={pillPositions}
            onChange={(pillPosition) => save({ pillPosition })}
          />
        </SettingRow>
      )}
      {settings && (
        <SettingRow label={texts.opensRecording} help={texts.opensRecordingHelp}>
          <Switch
            label={texts.opensRecording}
            isOn={settings.opensRecording}
            onChange={(opensRecording) => save({ opensRecording })}
          />
        </SettingRow>
      )}
      <ShortcutSettings settings={settings} save={save} onError={onError} />
    </SettingsCard>
  );
}
