import { invoke } from "@tauri-apps/api/core";
import { Gem } from "lucide-react";
import { Fragment, useState } from "react";
import { Button } from "@/components/ui/Button";
import { Switch } from "@/components/ui/Switch";
import { useI18n } from "@/i18n/i18n";
import type { Notify } from "@/lib/notices";
import { splitPath } from "@/lib/split-path";
import type { Settings } from "@/lib/use-settings";
import { InfoPopover } from "./InfoPopover";
import { SettingRow } from "./SettingsCard";
import { VaultDialog } from "./VaultDialog";

const DEFAULT_FOLDER = "Griska";
type IntegrationSettingsProps = {
  /** `undefined` while loading. */
  settings: Settings | undefined;
  save: (change: Partial<Settings>) => void;
  onError: Notify;
};

export function IntegrationSettings({ settings, save, onError }: IntegrationSettingsProps) {
  const texts = useI18n().t.settings.obsidian;
  const [isPicking, setIsPicking] = useState(false);
  const vault = settings?.obsidianVault;
  const vaultName = vault && splitPath(vault).name;

  /** Asks for a folder. `undefined` when the user gives up or it is not a good one. */
  async function choose(command: string, args?: Record<string, unknown>) {
    try {
      return (await invoke<string | null>(command, args)) ?? undefined;
    } catch (error) {
      onError(String(error));
      return undefined;
    }
  }

  // The folder was of the other vault.
  const connect = (path: string) => save({ obsidianVault: path, obsidianFolder: DEFAULT_FOLDER });

  async function chooseVault() {
    const path = await choose("choose_obsidian_vault");
    if (path) connect(path);
  }

  const chooseTemplate = () => choose("choose_obsidian_template", { vault });

  async function chooseFolder() {
    const folder = await choose("choose_obsidian_folder", { vault });
    if (folder) save({ obsidianFolder: folder });
  }

  return (
    <section
      aria-labelledby="obsidian-title"
      className="overflow-hidden rounded-xl border border-line bg-surface-translucent"
    >
      <div className="flex items-center gap-4 px-4.5 py-4.5">
        <span
          data-tone="violet"
          className="cover-gradient grid size-11 shrink-0 place-items-center rounded-xl border border-line-strong text-(--tone-highlight)"
        >
          <Gem size={21} strokeWidth={1.6} aria-hidden="true" />
        </span>
        <div className="flex min-w-0 flex-1 flex-col gap-0.75">
          <span className="flex items-center gap-2.5">
            <h3 id="obsidian-title" className="text-xl font-semibold">
              Obsidian
            </h3>
            {vault && (
              <span className="flex items-center gap-1.5 rounded-full bg-primary/12 px-2 py-0.5 text-2xs font-medium text-primary">
                <span className="size-1.5 rounded-full bg-primary" />
                {texts.connected}
              </span>
            )}
          </span>
          <span className="text-sm leading-[1.45] text-muted">{texts.help}</span>
        </div>
        {vault ? (
          <Button onClick={() => save({ obsidianVault: null })}>{texts.disconnect}</Button>
        ) : (
          <Button variant="primary" disabled={!settings} onClick={() => setIsPicking(true)}>
            {texts.connect}
          </Button>
        )}
      </div>
      {settings && vault && (
        <div className="flex flex-col divide-y divide-line-subtle border-t border-line px-4.5">
          <SettingRow
            label={texts.vault}
            labelAction={<InfoPopover label={texts.cloudAbout}>{texts.cloudHelp}</InfoPopover>}
            help={
              <span title={vault} className="block truncate">
                {vault}
              </span>
            }
          >
            <Button onClick={() => setIsPicking(true)}>{texts.change}</Button>
          </SettingRow>
          <SettingRow
            label={texts.folder}
            help={
              <span className="break-words">
                {vaultName} / <span className="text-soft">{settings.obsidianFolder}</span>
              </span>
            }
          >
            <Button onClick={() => void chooseFolder()}>{texts.choose}</Button>
          </SettingRow>
          <TemplateRow
            label={texts.template}
            about={texts.templateAbout}
            content="transcript"
            file={settings.obsidianTemplate}
            onChoose={async () => {
              const file = await chooseTemplate();
              if (file) save({ obsidianTemplate: file });
            }}
            onReset={() => save({ obsidianTemplate: null })}
          />
          <TemplateRow
            label={texts.summaryTemplate}
            about={texts.summaryTemplateAbout}
            content="summary"
            file={settings.obsidianSummaryTemplate}
            onChoose={async () => {
              const file = await chooseTemplate();
              if (file) save({ obsidianSummaryTemplate: file });
            }}
            onReset={() => save({ obsidianSummaryTemplate: null })}
          />
          <SettingRow label={texts.auto} help={texts.autoHelp}>
            <Switch
              label={texts.auto}
              isOn={settings.obsidianAuto}
              onChange={(obsidianAuto) => save({ obsidianAuto })}
            />
          </SettingRow>
          <SettingRow label={texts.summaryAuto} help={texts.summaryAutoHelp}>
            <Switch
              label={texts.summaryAuto}
              isOn={settings.obsidianSummaryAuto}
              onChange={(obsidianSummaryAuto) => save({ obsidianSummaryAuto })}
            />
          </SettingRow>
        </div>
      )}
      <VaultDialog
        isOpen={isPicking}
        onOpenChange={setIsPicking}
        current={vault}
        onPick={connect}
        onChoose={() => void chooseVault()}
      />
    </section>
  );
}

type TemplateRowProps = {
  label: string;
  /** Names the button that explains the tags. */
  about: string;
  /** The tag that the text of the note takes the place of. */
  content: "transcript" | "summary";
  /** `null` for the one of the app. */
  file: string | null;
  onChoose: () => Promise<void>;
  onReset: () => void;
};

function TemplateRow({ label, about, content, file, onChoose, onReset }: TemplateRowProps) {
  const texts = useI18n().t.settings.obsidian;
  /** The name of the recording is the name of the file, which Obsidian shows as the title. */
  const variables = ["date", content] as const;

  return (
    <SettingRow
      label={label}
      labelAction={
        <InfoPopover label={about}>
          <span>{texts.templateHelp}</span>
          <span className="grid grid-cols-[auto_1fr] items-baseline gap-x-3 gap-y-2">
            {variables.map((name) => (
              <Fragment key={name}>
                <code className="text-primary select-text">{`{{${name}}}`}</code>
                <span className="text-soft">{texts.variables[name]}</span>
              </Fragment>
            ))}
          </span>
        </InfoPopover>
      }
      help={
        <span title={file ?? undefined} className="block truncate">
          {file ? splitPath(file).name : texts.templateDefault}
        </span>
      }
    >
      <div className="flex gap-2">
        {file && (
          <Button variant="ghost" onClick={onReset}>
            {texts.templateReset}
          </Button>
        )}
        <Button onClick={() => void onChoose()}>
          {file ? texts.change : texts.templateChoose}
        </Button>
      </div>
    </SettingRow>
  );
}
