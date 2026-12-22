import * as Dialog from "@radix-ui/react-dialog";
import { invoke } from "@tauri-apps/api/core";
import { Check, ExternalLink, ShieldCheck, X } from "lucide-react";
import { type FormEvent, useEffect, useRef, useState } from "react";
import { Button } from "@/components/ui/Button";
import { Select } from "@/components/ui/Select";
import { useI18n } from "@/i18n/i18n";
import { type Provider, type ProviderModel, providerLabels, providerNames } from "@/lib/use-summary";
import { ModelSelect } from "./ModelSelect";

type ProviderDialogProps = {
  onClose: () => void;
  /** What is in use, if anything. A new key of the same provider keeps the model when it can. */
  current: { provider: Provider; model: string | null } | null;
  /** Of the providers that were left for another. */
  lastModels: Partial<Record<Provider, string>>;
  /** The key is already saved. */
  onConnect: (provider: Provider, model: string) => void;
  /** The key is already deleted. */
  onForget: (provider: Provider) => void;
};

const options = (Object.keys(providerLabels) as Provider[]).map((value) => ({
  value,
  label: providerLabels[value],
}));

const linkClass =
  "flex items-center gap-1 text-sm text-primary underline-offset-2 hover:underline disabled:opacity-50";

/** Asks for the key, unless there is a saved one, and then for the model, and tests both. Mounted only while open, so that the key is forgotten. */
export function ProviderDialog({
  onClose,
  current,
  lastModels,
  onConnect,
  onForget,
}: ProviderDialogProps) {
  const { t } = useI18n();
  const texts = t.settings.summaries;
  const [provider, setProvider] = useState<Provider>(current?.provider ?? "openai");
  const currentModel = current?.provider === provider ? current.model : null;
  const [key, setKey] = useState("");
  /** Of the provider on the screen. `undefined` until the vault answers. */
  const [hasSavedKey, setHasSavedKey] = useState<boolean>();
  const [wantsOtherKey, setWantsOtherKey] = useState(false);
  const usesSavedKey = hasSavedKey === true && !wantsOtherKey;
  /** What the commands receive: `null` means the saved one. */
  const sentKey = usesSavedKey ? null : key;
  /** `undefined` until the key is accepted. */
  const [models, setModels] = useState<ProviderModel[]>();
  const [model, setModel] = useState<string>();
  const [isBusy, setIsBusy] = useState(false);
  const [error, setError] = useState<string>();

  /** Whether the user gave up, maybe during a test. */
  const isClosed = useRef(false);

  useEffect(() => {
    isClosed.current = false;
    return () => {
      isClosed.current = true;
    };
  }, []);

  useEffect(() => {
    let isCurrent = true;
    invoke<boolean>("has_provider_key", { provider }).then(
      (hasKey) => isCurrent && setHasSavedKey(hasKey),
      (reason) => {
        if (!isCurrent) return;
        setHasSavedKey(false);
        setError(String(reason));
      },
    );
    return () => {
      isCurrent = false;
    };
  }, [provider]);

  async function connect(chosen: string) {
    if (isClosed.current) return;
    if (!usesSavedKey) await invoke("connect_provider", { provider, key });
    onConnect(provider, chosen);
    onClose();
  }

  async function advance() {
    if (models) {
      if (!model) return;
      await invoke("check_model", { provider, key: sentKey, model });
      await connect(model);
      return;
    }
    const found = await invoke<ProviderModel[]>("check_provider", {
      provider,
      key: sentKey,
    });
    const has = (wanted: string | null) => found.some(({ id }) => id === wanted);
    // With the saved key, who comes here wants another model.
    if (usesSavedKey || !currentModel || !has(currentModel)) {
      const last = currentModel ?? lastModels[provider] ?? null;
      setModels(found);
      if (last && has(last)) setModel(last);
      return;
    }
    // The key may list the models and not be allowed to use them.
    try {
      await invoke("check_model", { provider, key, model: currentModel });
    } catch (reason) {
      setModels(found);
      setModel(currentModel);
      throw reason;
    }
    await connect(currentModel);
  }

  async function submit(event: FormEvent) {
    event.preventDefault();
    setIsBusy(true);
    setError(undefined);
    try {
      await advance();
    } catch (reason) {
      setError(String(reason));
    } finally {
      setIsBusy(false);
    }
  }

  function changeProvider(next: Provider) {
    if (next === provider) return;
    setProvider(next);
    // It must never be sent to another company.
    setKey("");
    setHasSavedKey(undefined);
    setWantsOtherKey(false);
    setError(undefined);
  }

  async function forgetKey() {
    setIsBusy(true);
    setError(undefined);
    try {
      await invoke("disconnect_provider", { provider });
      setHasSavedKey(false);
      onForget(provider);
    } catch (reason) {
      setError(String(reason));
    } finally {
      setIsBusy(false);
    }
  }

  const open = (page: "keys" | "pricing") =>
    void invoke("open_link", { link: `${provider}${page}` }).catch((reason: unknown) =>
      setError(String(reason)),
    );

  return (
    <Dialog.Root open onOpenChange={(isOpen) => !isOpen && onClose()}>
      <Dialog.Portal>
        <Dialog.Overlay className="fixed inset-0 z-40 bg-overlay" />
        <Dialog.Content className="fixed top-1/2 left-1/2 z-50 max-h-[90vh] w-115 max-w-[calc(100vw-2rem)] -translate-1/2 overflow-y-auto rounded-xl border border-line-strong bg-menu shadow-menu">
          <form onSubmit={(event) => void submit(event)} className="flex flex-col gap-4 p-5">
            <div className="flex items-start justify-between gap-4">
              <div className="flex flex-col gap-1">
                <Dialog.Title className="text-xl font-semibold">
                  {models ? texts.pickModel : texts.title}
                </Dialog.Title>
                <Dialog.Description className="text-md leading-[1.5] text-muted">
                  {models ? texts.prices : texts.connectHelp}
                </Dialog.Description>
              </div>
              <Dialog.Close
                aria-label={t.common.close}
                className="-mt-1 -mr-1.5 grid size-7 shrink-0 place-items-center rounded-md text-muted transition-colors duration-120 hover:bg-surface-hover hover:text-foreground"
              >
                <X size={16} strokeWidth={1.75} aria-hidden="true" />
              </Dialog.Close>
            </div>
            {models ? (
              <div className="flex items-center justify-between gap-4">
                <ModelSelect value={model} models={models} onChange={setModel} disabled={isBusy} />
                <button type="button" onClick={() => open("pricing")} className={linkClass}>
                  {texts.seePrices}
                  <ExternalLink size={13} aria-hidden="true" />
                </button>
              </div>
            ) : (
              <>
                <div className="flex items-center justify-between gap-4 text-md">
                  {texts.provider}
                  <Select
                    label={texts.provider}
                    value={provider}
                    options={options}
                    onChange={changeProvider}
                    disabled={isBusy}
                  />
                </div>
                {usesSavedKey ? (
                  <div className="flex flex-col gap-1.5 text-md">
                    <span className="flex items-center justify-between gap-4">
                      {texts.key}
                      <span className="flex items-center gap-1.5 text-muted">
                        <Check size={14} aria-hidden="true" className="text-primary" />
                        {texts.savedKey}
                      </span>
                    </span>
                    <span className="flex justify-end gap-4">
                      <button
                        type="button"
                        disabled={isBusy}
                        onClick={() => {
                          setWantsOtherKey(true);
                          setError(undefined);
                        }}
                        className={linkClass}
                      >
                        {texts.useOtherKey}
                      </button>
                      <button
                        type="button"
                        disabled={isBusy}
                        onClick={() => void forgetKey()}
                        className={linkClass}
                      >
                        {texts.forgetKey}
                      </button>
                    </span>
                  </div>
                ) : (
                  <div className="flex flex-col gap-1.5">
                    <span className="flex items-center justify-between text-md">
                      <label htmlFor="provider-key">{texts.key}</label>
                      <button type="button" onClick={() => open("keys")} className={linkClass}>
                        {texts.createKey}
                        <ExternalLink size={13} aria-hidden="true" />
                      </button>
                    </span>
                    <input
                      id="provider-key"
                      type="password"
                      autoComplete="off"
                      spellCheck={false}
                      value={key}
                      autoFocus={wantsOtherKey}
                      disabled={isBusy || hasSavedKey === undefined}
                      onChange={(event) => setKey(event.target.value)}
                      className="h-9 rounded-md border border-line-control bg-surface px-3 text-md text-foreground outline-none transition-colors duration-120 focus:border-primary"
                    />
                  </div>
                )}
                <p className="flex gap-2.5 text-sm leading-[1.5] text-muted">
                  <ShieldCheck size={15} strokeWidth={1.75} aria-hidden="true" className="mt-0.5 shrink-0" />
                  {texts.sends(providerNames[provider])} {texts.terms[provider]}
                </p>
              </>
            )}
            {error && (
              <p role="alert" className="text-sm leading-[1.5] text-warning">
                {error}
              </p>
            )}
            <div className="flex justify-end gap-2">
              {models && (
                <Button
                  variant="ghost"
                  disabled={isBusy}
                  onClick={() => {
                    setModels(undefined);
                    setModel(undefined);
                    setError(undefined);
                  }}
                >
                  {texts.back}
                </Button>
              )}
              <Button onClick={onClose}>{t.common.cancel}</Button>
              <Button
                type="submit"
                variant="primary"
                disabled={isBusy || (models ? !model : !usesSavedKey && !key.trim())}
              >
                {isBusy ? texts.checking : models ? texts.connect : texts.continue}
              </Button>
            </div>
          </form>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
