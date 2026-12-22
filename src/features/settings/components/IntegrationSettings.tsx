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
import { IntegrationGroup, IntegrationSection } from "./IntegrationSection";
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
    <IntegrationSection
      icon={Gem}
      tone="violet"
      title="Obsidian"
      help={texts.help}
      connected={vault ? texts.connected : undefined}
      action={
        vault ? (
          <Button onClick={() => save({ obsidianVault: null })}>{texts.disconnect}</Button>
        ) : (
          <Button variant="primary" disabled={!settings} onClick={() => setIsPicking(true)}>
            {texts.connect}
          </Button>
        )
      }
    >
      {settings && vault && (
        <>
          <IntegrationGroup title={texts.groups.where}>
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
          </IntegrationGroup>
          <IntegrationGroup title={texts.groups.transcripts}>
            <SettingRow label={texts.send} help={texts.autoHelp}>
              <Switch
                label={texts.auto}
                isOn={settings.obsidianAuto}
                onChange={(obsidianAuto) => save({ obsidianAuto })}
              />
            </SettingRow>
            <TemplateRow
              about={texts.templateAbout}
              content="transcript"
              file={settings.obsidianTemplate}
              onChoose={async () => {
                const file = await chooseTemplate();
                if (file) save({ obsidianTemplate: file });
              }}
              onReset={() => save({ obsidianTemplate: null })}
            />
          </IntegrationGroup>
          <IntegrationGroup title={texts.groups.summaries}>
            <SettingRow label={texts.send} help={texts.summaryAutoHelp}>
              <Switch
                label={texts.summaryAuto}
                isOn={settings.obsidianSummaryAuto}
                onChange={(obsidianSummaryAuto) => save({ obsidianSummaryAuto })}
              />
            </SettingRow>
            <TemplateRow
              about={texts.summaryTemplateAbout}
              content="summary"
              file={settings.obsidianSummaryTemplate}
              onChoose={async () => {
                const file = await chooseTemplate();
                if (file) save({ obsidianSummaryTemplate: file });
              }}
              onReset={() => save({ obsidianSummaryTemplate: null })}
            />
          </IntegrationGroup>
        </>
      )}
      <VaultDialog
        isOpen={isPicking}
        onOpenChange={setIsPicking}
        current={vault}
        onPick={connect}
        onChoose={() => void chooseVault()}
      />
    </IntegrationSection>
  );
}

type TemplateRowProps = {
  /** Names the button that explains the tags. */
  about: string;
  /** The tag that the text of the note takes the place of. */
  content: "transcript" | "summary";
  /** `null` for the one of the app. */
  file: string | null;
  onChoose: () => Promise<void>;
  onReset: () => void;
};

function TemplateRow({ about, content, file, onChoose, onReset }: TemplateRowProps) {
  const texts = useI18n().t.settings.obsidian;
  /** The name of the recording is the name of the file, which Obsidian shows as the title. */
  const variables = ["date", content] as const;

  return (
    <SettingRow
      label={texts.template}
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
