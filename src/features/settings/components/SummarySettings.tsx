import { invoke } from "@tauri-apps/api/core";
import { Sparkles } from "lucide-react";
import { useState } from "react";
import { Button } from "@/components/ui/Button";
import { Switch } from "@/components/ui/Switch";
import { useI18n } from "@/i18n/i18n";
import type { Notify } from "@/lib/notices";
import type { Settings } from "@/lib/use-settings";
import { type Provider, type ProviderModel, providerLabels } from "@/lib/use-summary";
import { ModelSelect } from "./ModelSelect";
import { ProviderDialog } from "./ProviderDialog";
import { SettingRow } from "./SettingsCard";

type SummarySettingsProps = {
  /** `undefined` while loading. */
  settings: Settings | undefined;
  save: (change: Partial<Settings>) => void;
  onError: Notify;
};

/** The next account must be charged alone only if the user asks again. */
const NOT_CONNECTED = { summaryProvider: null, summaryModel: null, summaryAuto: false };

/** Who writes the summaries, and with which model. */
export function SummarySettings({ settings, save, onError }: SummarySettingsProps) {
  const texts = useI18n().t.settings.summaries;
  const [isConnecting, setIsConnecting] = useState(false);
  const [isBusy, setIsBusy] = useState(false);
  /** `undefined` until the menu opens. */
  const [models, setModels] = useState<ProviderModel[]>();
  const provider = settings?.summaryProvider;
  const model = settings?.summaryModel ?? undefined;

  async function run(action: () => Promise<void>) {
    setIsBusy(true);
    try {
      await action();
    } catch (error) {
      onError(String(error));
    } finally {
      setIsBusy(false);
    }
  }

  // Without waiting on the screen, because a disabled menu would close.
  const load = () =>
    invoke<ProviderModel[]>("list_provider_models", { provider }).then(setModels, (error) =>
      onError(String(error)),
    );

  const change = (next: string) =>
    void run(async () => {
      if (next === model) return;
      await invoke("check_model", { provider, key: null, model: next });
      save({ summaryModel: next });
    });

  const disconnect = () =>
    void run(async () => {
      await invoke("disconnect_provider", { provider });
      save(NOT_CONNECTED);
    });

  /** Its key is already deleted. */
  const forget = (forgotten: Provider) => {
    setModels(undefined);
    if (forgotten === provider) save(NOT_CONNECTED);
  };

  /** The key is already saved. */
  function connect(next: Provider, nextModel: string) {
    // They may be of another account.
    setModels(undefined);
    if (!provider || provider === next) {
      save({ summaryProvider: next, summaryModel: nextModel });
      return;
    }
    // The other account must be charged alone only if the user asks again.
    save({
      summaryProvider: next,
      summaryModel: nextModel,
      summaryModels: model
        ? { ...settings?.summaryModels, [provider]: model }
        : settings?.summaryModels,
      summaryAuto: false,
    });
  }

  // The one in use stays on the screen, even when the provider no longer has it.
  const options = [...(models ?? [])];
  if (model && !options.some(({ id }) => id === model)) {
    options.unshift({ id: model, shutdownDate: null });
  }

  return (
    <section
      aria-labelledby="summaries-title"
      className="overflow-hidden rounded-xl border border-line bg-surface-translucent"
    >
      <div className="flex items-center gap-4 px-4.5 py-4.5">
        <span
          data-tone="teal"
          className="cover-gradient grid size-11 shrink-0 place-items-center rounded-xl border border-line-strong text-(--tone-highlight)"
        >
          <Sparkles size={21} strokeWidth={1.6} aria-hidden="true" />
        </span>
        <div className="flex min-w-0 flex-1 flex-col gap-0.75">
          <span className="flex items-center gap-2.5">
            <h3 id="summaries-title" className="text-xl font-semibold">
              {texts.title}
            </h3>
            {provider && (
              <span className="flex items-center gap-1.5 rounded-full bg-primary/12 px-2 py-0.5 text-2xs font-medium text-primary">
                <span className="size-1.5 rounded-full bg-primary" />
                {texts.connected}
              </span>
            )}
          </span>
          <span className="text-sm leading-[1.45] text-muted">{texts.help}</span>
        </div>
        {provider ? (
          <Button disabled={isBusy} onClick={disconnect}>
            {texts.disconnect}
          </Button>
        ) : (
          <Button variant="primary" disabled={!settings} onClick={() => setIsConnecting(true)}>
            {texts.connect}
          </Button>
        )}
      </div>
      {settings && provider && (
        <div className="flex flex-col divide-y divide-line-subtle border-t border-line px-4.5">
          <SettingRow label={texts.provider} help={providerLabels[provider]}>
            <Button disabled={isBusy} onClick={() => setIsConnecting(true)}>
              {texts.change}
            </Button>
          </SettingRow>
          <SettingRow label={texts.model} help={isBusy ? texts.checking : texts.prices}>
            <ModelSelect
              value={model}
              models={options}
              onChange={change}
              disabled={isBusy}
              onOpenChange={(isOpen) => isOpen && void load()}
            />
          </SettingRow>
          <SettingRow label={texts.auto} help={texts.autoHelp}>
            <Switch
              label={texts.auto}
              isOn={settings.summaryAuto}
              onChange={(summaryAuto) => save({ summaryAuto })}
            />
          </SettingRow>
        </div>
      )}
      {isConnecting && (
        <ProviderDialog
          onClose={() => setIsConnecting(false)}
          current={provider ? { provider, model: model ?? null } : null}
          lastModels={settings?.summaryModels ?? {}}
          onConnect={connect}
          onForget={forget}
        />
      )}
    </section>
  );
}
