import type { ReactNode } from "react";
import { cn } from "@/lib/cn";
import type { AudioFormat } from "@/lib/recording";
import { useSettings, type TranscriptionMode } from "@/lib/use-settings";

type Option<T extends string> = { value: T; label: string; detail: string };

const formats: Option<AudioFormat>[] = [
  { value: "flac", label: "FLAC", detail: "Menor, sem perda de qualidade" },
  { value: "wav", label: "WAV", detail: "Maior, sem conversão ao parar" },
];

const transcriptionModes: Option<TranscriptionMode>[] = [
  { value: "manual", label: "Manual", detail: "Você escolhe quando transcrever" },
  {
    value: "automatic",
    label: "Automática",
    detail: "Começa quando a gravação termina de ser salva",
  },
];

type OptionGroupProps<T extends string> = {
  name: string;
  title: string;
  options: Option<T>[];
  /** `undefined` while loading. */
  selected: T | undefined;
  onSelect: (value: T) => void;
  /** Explanation below the options. */
  children: ReactNode;
};

function OptionGroup<T extends string>({
  name,
  title,
  options,
  selected,
  onSelect,
  children,
}: OptionGroupProps<T>) {
  return (
    <fieldset disabled={selected === undefined} className="flex max-w-140 flex-col gap-2.5">
      <legend className="mb-3 text-2xl font-bold tracking-[-0.01em]">{title}</legend>
      {options.map(({ value, label, detail }) => {
        const isSelected = selected === value;
        return (
          <label
            key={value}
            className={cn(
              "flex items-center gap-3 rounded-xl border p-3.5 transition-colors duration-120",
              isSelected
                ? "border-primary bg-surface-active"
                : "border-line bg-surface-translucent hover:border-line-control-hover",
            )}
          >
            <input
              type="radio"
              name={name}
              value={value}
              checked={isSelected}
              onChange={() => onSelect(value)}
              className="size-4 accent-primary"
            />
            <span className="flex flex-col gap-0.5">
              <span className="text-lg font-semibold">{label}</span>
              <span className="text-sm text-muted">{detail}</span>
            </span>
          </label>
        );
      })}
      <p className="text-sm leading-[1.55] text-subtle">{children}</p>
    </fieldset>
  );
}

export function Settings({ onError }: { onError: (message: string) => void }) {
  const { settings, save } = useSettings(onError);

  return (
    <div className="mx-auto flex max-w-content flex-col gap-8 px-5.5 pt-5 pb-7">
      <OptionGroup
        name="audio-format"
        title="Formato do arquivo"
        options={formats}
        selected={settings?.audioFormat}
        onSelect={(audioFormat) => save({ audioFormat })}
      >
        Vale para as próximas gravações.
      </OptionGroup>
      <OptionGroup
        name="transcription"
        title="Transcrição"
        options={transcriptionModes}
        selected={settings?.transcription}
        onSelect={(transcription) => save({ transcription })}
      >
        Usa um modelo de cerca de 670 MB, baixado na primeira vez que o app é aberto. O áudio não
        sai deste computador.
        Modelo Parakeet TDT 0.6B v3, da NVIDIA (CC-BY-4.0).
      </OptionGroup>
    </div>
  );
}
