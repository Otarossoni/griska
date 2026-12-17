import { Button } from "@/components/ui/Button";
import { DeviceIcon } from "@/components/ui/DeviceIcon";
import { DeviceMenu } from "@/components/ui/DeviceMenu";
import { audioSourceLabels } from "@/lib/audio-source-labels";
import type { AudioSource, AudioSources } from "@/lib/use-audio-sources";
import { LevelMeter } from "@/components/ui/LevelMeter";

type DeviceCardProps = {
  kind: keyof AudioSources;
  source: AudioSource;
  isLocked: boolean;
};

export function DeviceCard({ kind, source, isLocked }: DeviceCardProps) {
  const { selected, isLoading } = source;
  const { direction, name } = audioSourceLabels[kind];

  return (
    <div className="flex items-center gap-3 rounded-xl border border-line bg-surface-translucent p-3 pl-3.5">
      <div className="grid size-9 shrink-0 place-items-center rounded-lg border border-line-strong text-soft">
        <DeviceIcon kind={kind} />
      </div>
      <div className="flex min-w-0 flex-1 flex-col gap-0.75">
        <h3 className="text-lg font-semibold">
          {direction} <span className="font-normal text-subtle">·</span> {name}
        </h3>
        <div className="flex items-center gap-2 text-sm text-muted">
          <span title={selected?.name} className="truncate">
            {selected?.name ?? (isLoading ? "Procurando…" : "Nenhum dispositivo encontrado")}
          </span>
          <LevelMeter isAvailable={selected !== undefined} />
        </div>
      </div>
      <DeviceMenu source={source} isLocked={isLocked}>
        <Button size="sm" aria-label={`Alterar ${name}`}>
          Alterar
        </Button>
      </DeviceMenu>
    </div>
  );
}
