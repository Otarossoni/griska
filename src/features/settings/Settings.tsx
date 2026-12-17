import { useState } from "react";
import { cn } from "@/lib/cn";
import { useSettings } from "@/lib/use-settings";
import { GeneralSettings } from "./components/GeneralSettings";
import { RecordingSettings } from "./components/RecordingSettings";
import { UnderConstruction } from "./components/UnderConstruction";

const categories = {
  general: ["Geral", "Idioma, aparência e comportamento da janela."],
  audio: ["Áudio", "Dispositivos usados para capturar sua voz e o som do computador."],
  recording: ["Gravação", "Formato dos novos arquivos e transcrição."],
  storage: ["Armazenamento", "Onde as gravações ficam salvas neste computador."],
  integrations: [
    "Integrações",
    "Conecte o Griska a aplicativos instalados neste computador. Nada é enviado pela internet.",
  ],
  privacy: ["Privacidade", "Como o Griska trata a captura e os seus dados."],
  about: ["Sobre", "Versão, licenças e atualizações."],
} satisfies Record<string, [title: string, description: string]>;

type Category = keyof typeof categories;

export function Settings({ onError }: { onError: (message: string) => void }) {
  const { settings, save } = useSettings(onError);
  const [category, setCategory] = useState<Category>("general");
  const [title, description] = categories[category];

  return (
    <div className="flex max-w-275 flex-wrap items-start gap-7 px-5.5 pt-5 pb-7">
      <nav aria-label="Categorias" className="flex shrink-0 basis-45 flex-col gap-0.5">
        {(Object.keys(categories) as Category[]).map((key) => {
          const isCurrent = key === category;
          return (
            <button
              key={key}
              type="button"
              aria-current={isCurrent ? "page" : undefined}
              onClick={() => setCategory(key)}
              className={cn(
                "flex h-8.5 items-center rounded-md px-3 text-left text-base transition-colors duration-120",
                isCurrent
                  ? "bg-surface-active font-semibold text-foreground"
                  : "text-nav hover:bg-surface-hover hover:text-foreground",
              )}
            >
              {categories[key][0]}
            </button>
          );
        })}
      </nav>
      <section aria-labelledby="settings-title" className="flex min-w-0 flex-1 basis-130 flex-col gap-3.5">
        <div className="flex flex-col gap-1">
          <h2 id="settings-title" className="text-2xl font-bold tracking-[-0.02em]">
            {title}
          </h2>
          <span className="text-md text-muted">{description}</span>
        </div>
        {category === "general" ? (
          <GeneralSettings settings={settings} save={save} />
        ) : category === "recording" ? (
          <RecordingSettings settings={settings} save={save} />
        ) : (
          <UnderConstruction />
        )}
      </section>
    </div>
  );
}
