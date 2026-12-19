import { Switch } from "@/components/ui/Switch";
import { Button } from "@/components/ui/Button";
import { useI18n } from "@/i18n/i18n";
import type { Settings } from "@/lib/use-settings";
import { useShortcuts } from "@/lib/use-shortcuts";
import { SettingRow } from "./SettingsCard";
import { ShortcutField } from "./ShortcutField";

const actions = ["record", "pause", "dictate"] as const;

type ShortcutSettingsProps = {
  /** `undefined` while loading. */
  settings: Settings | undefined;
  save: (change: Partial<Settings>) => void;
  onError: (message: string) => void;
};

/** Keys that work in any program. On Wayland, the desktop owns them and may ask the user. */
export function ShortcutSettings({ settings, save, onError }: ShortcutSettingsProps) {
  const texts = useI18n().t.settings.shortcuts;
  const { support, keys, isWaiting, turn, change, openSystem } = useShortcuts(
    settings,
    save,
    onError,
  );
  const isUnsupported = support === "none";
  const isOn = !isUnsupported && (settings?.shortcuts ?? false);
  const helps = {
    app: texts.help,
    prompt: `${texts.help} ${texts.promptHelp}`,
    system: `${texts.help} ${texts.systemHelp}`,
    none: texts.unsupported,
  };

  return (
    <>
      <SettingRow
        label={texts.label}
        help={isWaiting ? texts.waiting : helps[support ?? "app"]}
      >
        <Switch
          label={texts.label}
          isOn={isOn}
          onChange={turn}
          disabled={!settings || !support || isUnsupported || isWaiting}
        />
      </SettingRow>
      {(isOn || isUnsupported) &&
        actions.map((action) => {
          const { label = null, problem = null } = keys?.[action] ?? {};
          return (
            <SettingRow
              key={action}
              label={texts[action]}
              help={
                problem ? (
                  <span className="text-warning">{problem}</span>
                ) : (
                  action === "pause" && texts.pauseHelp
                )
              }
            >
              {isUnsupported ? (
                <code className="text-sm text-soft select-text">{`griska --${action}`}</code>
              ) : support === "system" ? (
                <Button size="sm" onClick={openSystem}>
                  {label ?? texts.openSystem}
                </Button>
              ) : (
                <ShortcutField
                  action={action}
                  name={texts[action]}
                  label={label}
                  onChange={(trigger) => change(action, trigger)}
                  onError={onError}
                  disabled={isWaiting}
                />
              )}
            </SettingRow>
          );
        })}
    </>
  );
}
