import { useState } from "react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import { useSettings } from "@/lib/use-settings";
import { GeneralSettings } from "./components/GeneralSettings";
import { RecordingSettings } from "./components/RecordingSettings";
import { UnderConstruction } from "./components/UnderConstruction";

/** Their texts are in `categories` of the settings in the catalogs. */
const categories = [
  "general",
  "audio",
  "recording",
  "storage",
  "integrations",
  "privacy",
  "about",
] as const;

type Category = (typeof categories)[number];

export function Settings({ onError }: { onError: (message: string) => void }) {
  const { settings, save } = useSettings(onError);
  const [category, setCategory] = useState<Category>("general");
  const { t } = useI18n();
  const { title, description } = t.settings.categories[category];

  return (
    <div className="flex max-w-275 animate-screen items-start gap-7 px-5.5 pt-5 pb-7">
      <nav aria-label={t.settings.categoriesLabel} className="flex w-45 shrink-0 flex-col gap-0.5">
        {categories.map((key) => {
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
              {t.settings.categories[key].title}
            </button>
          );
        })}
      </nav>
      <section aria-labelledby="settings-title" className="flex min-w-0 flex-1 flex-col gap-3.5">
        <div className="flex flex-col gap-1">
          <h2 id="settings-title" className="text-2xl font-bold tracking-[-0.02em]">
            {title}
          </h2>
          <span className="text-md text-muted">{description}</span>
        </div>
        {category === "general" ? (
          <GeneralSettings settings={settings} save={save} onError={onError} />
        ) : category === "recording" ? (
          <RecordingSettings settings={settings} save={save} />
        ) : (
          <UnderConstruction />
        )}
      </section>
    </div>
  );
}
