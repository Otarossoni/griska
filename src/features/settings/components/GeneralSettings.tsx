import { Select, type SelectOption } from "@/components/ui/Select";
import { Switch } from "@/components/ui/Switch";
import type { Theme } from "@/lib/theme";
import type { CloseAction, Settings } from "@/lib/use-settings";
import { SettingRow, SettingsCard } from "./SettingsCard";

const themes: SelectOption<Theme>[] = [
  { value: "dark", label: "Escuro" },
  { value: "light", label: "Claro" },
  { value: "system", label: "Seguir o sistema" },
];

type GeneralSettingsProps = {
  /** `undefined` while loading. */
  settings: Settings | undefined;
  save: (change: Partial<Settings>) => void;
};

export function GeneralSettings({ settings, save }: GeneralSettingsProps) {
  const hasTray = settings?.tray ?? true;
  const closeActions: SelectOption<CloseAction>[] = [
    { value: "tray", label: "Minimizar para a bandeja", disabled: !hasTray },
    { value: "quit", label: "Encerrar o aplicativo" },
    { value: "ask", label: "Perguntar sempre", disabled: !hasTray },
  ];

  function setTray(tray: boolean) {
    // Without the icon, a hidden window could not be brought back.
    save(tray ? { tray } : { tray, onClose: "quit" });
  }

  return (
    <SettingsCard>
      {/* Language and start-up are not built yet. */}
      <SettingRow label="Idioma" isComingSoon>
        <Select
          label="Idioma"
          value="pt-BR"
          options={[{ value: "pt-BR", label: "Português (Brasil)" }]}
          onChange={() => {}}
          disabled
        />
      </SettingRow>
      <SettingRow
        label="Tema"
        help="Escuro ou claro. “Seguir o sistema” acompanha o sistema operacional."
      >
        <Select
          label="Tema"
          value={settings?.theme}
          options={themes}
          onChange={(theme) => save({ theme })}
          disabled={settings === undefined}
        />
      </SettingRow>
      <SettingRow
        label="Inicializar junto ao sistema"
        help="Abre o Griska minimizado ao entrar na sua sessão."
        isComingSoon
      >
        <Switch label="Inicializar junto ao sistema" isOn={false} onChange={() => {}} disabled />
      </SettingRow>
      <SettingRow
        label="Minimizar para a bandeja do sistema"
        help="Mantém o aplicativo acessível pelo ícone na bandeja."
      >
        <Switch
          label="Minimizar para a bandeja do sistema"
          isOn={hasTray}
          onChange={setTray}
          disabled={settings === undefined}
        />
      </SettingRow>
      <SettingRow
        label="Ao fechar a janela"
        help={hasTray ? undefined : "Sem o ícone na bandeja, fechar a janela encerra o Griska."}
      >
        <Select
          label="Ao fechar a janela"
          value={settings?.onClose}
          options={closeActions}
          onChange={(onClose) => save({ onClose })}
          disabled={!hasTray || settings === undefined}
        />
      </SettingRow>
    </SettingsCard>
  );
}
