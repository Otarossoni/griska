import { Select, type SelectOption } from "@/components/ui/Select";
import { useI18n } from "@/i18n/i18n";
import { usePillSupport } from "@/lib/use-pill-support";
import type { PillMode, PillPosition, Settings } from "@/lib/use-settings";
import { SettingRow, SettingsCard, SettingsGroup } from "./SettingsCard";
import { ShortcutSettings } from "./ShortcutSettings";

type ControlSettingsProps = {
  /** `undefined` while loading. */
  settings: Settings | undefined;
  save: (change: Partial<Settings>) => void;
  onError: (message: string) => void;
};

/** What records and dictates without opening the window. */
export function ControlSettings({ settings, save, onError }: ControlSettingsProps) {
  const texts = useI18n().t.settings;
  const isPillSupported = usePillSupport();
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

  return (
    <>
      <SettingsGroup title={texts.groups.pill}>
        <SettingsCard>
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
        </SettingsCard>
      </SettingsGroup>
      <SettingsGroup title={texts.groups.shortcuts}>
        <SettingsCard>
          <ShortcutSettings settings={settings} save={save} onError={onError} />
        </SettingsCard>
      </SettingsGroup>
    </>
  );
}
