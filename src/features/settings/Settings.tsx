import { cn } from "@/lib/cn";
import type { AudioFormat } from "@/lib/recording";
import { useSettings } from "@/lib/use-settings";

const formats: { value: AudioFormat; label: string; detail: string }[] = [
  { value: "flac", label: "FLAC", detail: "Menor, sem perda de qualidade" },
  { value: "wav", label: "WAV", detail: "Maior, sem conversão ao parar" },
];

export function Settings({ onError }: { onError: (message: string) => void }) {
  const { settings, save } = useSettings(onError);

  return (
    <div className="mx-auto flex max-w-content flex-col gap-4 px-5.5 pt-5 pb-7">
      <fieldset className="flex max-w-140 flex-col gap-2.5">
        <legend className="mb-3 text-2xl font-bold tracking-[-0.01em]">Formato do arquivo</legend>
        {formats.map(({ value, label, detail }) => {
          const isSelected = settings?.audioFormat === value;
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
                name="audio-format"
                value={value}
                checked={isSelected}
                onChange={() => void save({ audioFormat: value })}
                className="size-4 accent-primary"
              />
              <span className="flex flex-col gap-0.5">
                <span className="text-lg font-semibold">{label}</span>
                <span className="text-sm text-muted">{detail}</span>
              </span>
            </label>
          );
        })}
        <p className="text-sm text-subtle">Vale para as próximas gravações.</p>
      </fieldset>
    </div>
  );
}
