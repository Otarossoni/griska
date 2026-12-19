import { Button } from "@/components/ui/Button";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import { formatDecibels, toLoudness } from "@/lib/loudness";
import type { AudioSources } from "@/lib/use-audio-sources";
import { useDeviceTest } from "@/lib/use-device-test";

const SEGMENTS = 40;
/** From about -13 dB. */
const LOUD = 0.78;
/** From about -6 dB, where the sound may soon distort. */
const TOO_LOUD = 0.9;

const kinds = ["microphone", "system"] as const;

function segmentColor(position: number): string {
  if (position >= TOO_LOUD) return "bg-record";
  return position >= LOUD ? "bg-warning" : "bg-primary";
}

/** `null` when the source is not being measured. */
function Meter({ label, peak }: { label: string; peak: number | null }) {
  const litSegments = peak === null ? 0 : Math.round(toLoudness(peak) * SEGMENTS);
  return (
    <div className="flex items-center gap-3.5">
      <span className="w-32.5 shrink-0 truncate text-sm text-muted">{label}</span>
      <span aria-hidden="true" className="flex h-1.5 min-w-0 flex-1 gap-0.5">
        {Array.from({ length: SEGMENTS }, (_, index) => (
          <span
            key={index}
            className={cn(
              "flex-1 rounded-[1px]",
              index < litSegments ? segmentColor(index / SEGMENTS) : "bg-meter-off",
            )}
          />
        ))}
      </span>
      <span className="w-13 shrink-0 text-right text-xs text-muted tabular-nums">
        {peak === null ? "—" : formatDecibels(peak)}
      </span>
    </div>
  );
}

type DeviceTestProps = {
  audioSources: AudioSources;
  /** The devices are in use by a recording or a dictation. */
  isLocked: boolean;
  onError: (message: string) => void;
};

/** Apart from the settings, because it changes none of them. */
export function DeviceTest({ audioSources, isLocked, onError }: DeviceTestProps) {
  const { isRunning, isStarting, peaks, failed, hasDevice, start, stop } = useDeviceTest(
    audioSources,
    onError,
  );
  const { t } = useI18n();
  const texts = t.settings.deviceTest;

  return (
    <section
      aria-labelledby="device-test-title"
      className="flex flex-col gap-4 rounded-xl border border-line bg-surface-translucent px-4.5 py-4"
    >
      <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-3">
        <div className="flex min-w-0 flex-1 basis-45 flex-col gap-0.75">
          <h3 id="device-test-title" className="text-base font-semibold">
            {texts.title}
          </h3>
          <span className="text-sm leading-[1.45] text-muted">
            {isLocked ? texts.locked : texts.help}
          </span>
        </div>
        <Button
          size="sm"
          onClick={isRunning ? stop : start}
          disabled={isLocked || isStarting || (!isRunning && !hasDevice)}
        >
          {isRunning ? texts.stop : texts.start}
        </Button>
      </div>
      <div className="flex flex-col gap-3">
        {kinds.map((kind) => (
          <div key={kind} className="flex flex-col gap-1">
            <Meter
              label={t.audioSources[kind].name}
              peak={isRunning ? (peaks?.[kind] ?? null) : null}
            />
            <span role="status" className="text-sm text-warning empty:hidden">
              {failed[kind] && texts.failed}
            </span>
          </div>
        ))}
      </div>
    </section>
  );
}
