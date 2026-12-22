import { ChevronDown } from "lucide-react";
import { useEffect, useRef } from "react";
import { DeviceIcon } from "@/components/ui/DeviceIcon";
import { DeviceMenu } from "@/components/ui/DeviceMenu";
import { useI18n } from "@/i18n/i18n";
import { toLoudness } from "@/lib/loudness";
import { type AudioSources, requestedDevices } from "@/lib/use-audio-sources";
import { useDeviceTest } from "@/lib/use-device-test";
import { Step } from "./Step";

type DevicesStepProps = {
  /** The ones from the settings, so that a choice is kept. */
  audioSources: AudioSources;
  onBack: () => void;
  onNext: () => void;
  onError: (message: string) => void;
};

/** Measures the devices all the time, and once more when others are chosen or plugged in. */
function useConstantTest(audioSources: AudioSources, onError: (message: string) => void) {
  const test = useDeviceTest(audioSources, onError);
  const { microphoneId, systemId } = requestedDevices(audioSources);
  const devices = `${microphoneId}\n${systemId}`;
  /** Tried only once, so that devices that do not open are not tried in a loop. */
  const tried = useRef<string>(undefined);

  useEffect(() => {
    if (!test.hasDevice) tried.current = undefined;
    else if (!test.isRunning && !test.isStarting && tried.current !== devices) {
      tried.current = devices;
      test.start();
    }
  });
  useEffect(
    () => () => {
      tried.current = undefined;
    },
    [],
  );
  return test;
}

/** Each device shows its level at its bottom edge, so that the user sees that it hears. */
export function DevicesStep({ audioSources, onBack, onNext, onError }: DevicesStepProps) {
  const { t } = useI18n();
  const texts = t.onboarding;
  const { isRunning, peaks, failed } = useConstantTest(audioSources, onError);
  const missing = { microphone: texts.noMicrophone, system: texts.noOutput };

  return (
    <Step
      number={2}
      title={texts.devices}
      onBack={onBack}
      nextLabel={texts.continue}
      onNext={onNext}
    >
      <div className="flex flex-col gap-4">
        {(["microphone", "system"] as const).map((kind) => {
          const source = audioSources[kind];
          const { name } = t.audioSources[kind];
          const isMissing = !source.isLoading && !source.selected;
          const device = source.selected?.name ?? (isMissing ? missing[kind] : "");
          const level = Math.round(toLoudness(isRunning ? (peaks?.[kind] ?? 0) : 0) * 100);
          return (
            <section key={kind} aria-label={name} className="flex flex-col gap-2">
              <DeviceMenu source={source} fitsTrigger>
                <button
                  type="button"
                  title={`${name}: ${device}`}
                  aria-label={`${name}: ${device}`}
                  className="relative flex h-14 items-center gap-3 overflow-hidden rounded-lg bg-surface px-4 text-base hover:bg-surface-hover disabled:pointer-events-none"
                >
                  <span className="shrink-0 text-muted">
                    <DeviceIcon kind={kind} />
                  </span>
                  <span className="flex-1 truncate text-left">{device}</span>
                  <ChevronDown size={14} aria-hidden="true" className="shrink-0 text-muted" />
                  <span
                    aria-hidden="true"
                    data-level={level}
                    className="absolute bottom-0 left-0 h-0.5 bg-primary transition-[width] duration-100"
                    style={{ width: `${level}%` }}
                  />
                </button>
              </DeviceMenu>
              <span role="status" className="text-sm text-warning empty:hidden">
                {failed[kind] && t.settings.deviceTest.failed}
              </span>
            </section>
          );
        })}
      </div>
    </Step>
  );
}
