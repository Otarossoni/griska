import { useState, type RefObject } from "react";
import { Button } from "@/components/ui/Button";
import { DeviceIcon } from "@/components/ui/DeviceIcon";
import { DeviceMenu } from "@/components/ui/DeviceMenu";
import { LiveWave } from "@/components/ui/LiveWave";
import { MuteButton } from "@/components/ui/MuteButton";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import type { AudioSource, AudioSources } from "@/lib/use-audio-sources";
import type { RecorderState, SourceLevels } from "@/lib/use-recorder";
import { useTauriEvent } from "@/lib/use-tauri-event";

const waveColors = { microphone: "text-primary", system: "text-system" };

type SourceWaveProps = {
  kind: keyof AudioSources;
  levels: RefObject<SourceLevels>;
  isDimmed: boolean;
};

/** Keeps the levels to itself, because they change 10 times per second. Flat when not recording. */
function SourceWave({ kind, levels, isDimmed }: SourceWaveProps) {
  const [shown, setShown] = useState(() => levels.current[kind]);
  useTauriEvent("recorder-levels", () => setShown(levels.current[kind]));
  return (
    <LiveWave
      levels={shown}
      className={cn("min-h-0 w-full flex-1", waveColors[kind], isDimmed && "opacity-30")}
    />
  );
}

type HeroSourceProps = {
  kind: keyof AudioSources;
  source: AudioSource;
  state: RecorderState;
  levels: RefObject<SourceLevels>;
  isLocked: boolean;
  onMute: (muted: boolean) => void;
  /** The recording is being stopped or discarded. */
  isEnding: boolean;
};

/** A device in the hero, in the same place before and during a recording. */
export function HeroSource({
  kind,
  source,
  state,
  levels,
  isLocked,
  onMute,
  isEnding,
}: HeroSourceProps) {
  const { t } = useI18n();
  const { name } = t.audioSources[kind];
  const isRecording = state.status === "recording";
  const recorded = isRecording ? state.sources.find((item) => item.kind === kind) : undefined;
  const isMuted = recorded !== undefined && recorded.isMuted && !recorded.isLost;
  const deviceName = isRecording
    ? (recorded?.deviceName ?? t.home.notInRecording)
    : source.isOff
      ? t.common.off
      : (source.selected?.name ?? (source.isLoading ? t.common.searching : t.home.noDeviceFound));

  return (
    <li className="flex min-h-0 max-h-24 flex-1 flex-col gap-1.5">
      <div className="flex h-7 min-w-0 shrink-0 items-center gap-2 text-sm text-muted">
        <span className={cn("shrink-0", waveColors[kind])}>
          <DeviceIcon kind={kind} isOff={isMuted} />
        </span>
        <span className="shrink-0 font-semibold text-foreground">{name}</span>
        <span
          title={!isRecording && source.isOff ? t.common.offInSettings : deviceName}
          className={cn("truncate", isMuted && "text-warning")}
        >
          {isMuted ? t.common.off : deviceName}
        </span>
        {recorded?.isLost && (
          <span className="ml-auto shrink-0 text-warning">{t.common.disconnected}</span>
        )}
        {recorded && (
          <MuteButton
            source={recorded}
            onChange={onMute}
            isDisabled={isEnding}
            className="ml-auto bg-background/45"
          />
        )}
        {!isRecording && !source.isOff && (
          <DeviceMenu source={source} isLocked={isLocked}>
            <Button
              size="xs"
              aria-label={t.home.changeDevice(name)}
              className="ml-auto bg-background/45 text-foreground"
            >
              {t.home.change}
            </Button>
          </DeviceMenu>
        )}
      </div>
      <SourceWave
        // Each recording starts from an empty wave, and the last one does not stay after it.
        key={isRecording ? state.id : "idle"}
        kind={kind}
        levels={levels}
        isDimmed={
          !recorded || recorded.isLost || isMuted || (isRecording && state.sinceMs === null)
        }
      />
    </li>
  );
}
