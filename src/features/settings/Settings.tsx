import { useState } from "react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import type { AudioSources } from "@/lib/use-audio-sources";
import type { Settings as SavedSettings } from "@/lib/use-settings";
import { AboutSettings } from "./components/AboutSettings";
import { AudioSettings } from "./components/AudioSettings";
import { CorrectionSettings } from "./components/CorrectionSettings";
import { ControlSettings } from "./components/ControlSettings";
import { GeneralSettings } from "./components/GeneralSettings";
import { LicensesSettings } from "./components/LicensesSettings";
import { RecordingSettings } from "./components/RecordingSettings";
import { StorageSettings } from "./components/StorageSettings";
import { UnderConstruction } from "./components/UnderConstruction";
import type { Notify } from "@/lib/notices";

/**
 * Their texts are in `categories` of the settings in the catalogs. A new setting goes where its
 * subject is, not to the general ones for lack of a place. Past some 8 rows, split the screen.
 */
const categories = [
  "general",
  "controls",
  "audio",
  "recording",
  "transcription",
  "storage",
  "integrations",
  "about",
  "licenses",
] as const;

type Category = (typeof categories)[number];

type SettingsProps = {
  /** `undefined` while loading. */
  settings: SavedSettings | undefined;
  save: (change: Partial<SavedSettings>) => void;
  defaultSources: AudioSources;
  isRecording: boolean;
  isDictating: boolean;
  /** A problem, unless a copy says it worked. */
  onError: Notify;
};

export function Settings({
  settings,
  save,
  defaultSources,
  isRecording,
  isDictating,
  onError,
}: SettingsProps) {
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
                "flex h-8.5 items-center rounded-md px-3 text-left text-base -outline-offset-2 transition-colors duration-120",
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
        ) : category === "controls" ? (
          <ControlSettings settings={settings} save={save} onError={onError} />
        ) : category === "audio" ? (
          <AudioSettings
            settings={settings}
            save={save}
            defaultSources={defaultSources}
            isRecording={isRecording}
            isDictating={isDictating}
            onError={onError}
          />
        ) : category === "recording" ? (
          <RecordingSettings settings={settings} save={save} />
        ) : category === "transcription" ? (
          <CorrectionSettings
            corrections={settings?.corrections}
            onChange={(corrections) => save({ corrections })}
          />
        ) : category === "storage" ? (
          <StorageSettings onError={onError} />
        ) : category === "about" ? (
          <AboutSettings onError={onError} />
        ) : category === "licenses" ? (
          <LicensesSettings />
        ) : (
          <UnderConstruction />
        )}
      </section>
    </div>
  );
}
