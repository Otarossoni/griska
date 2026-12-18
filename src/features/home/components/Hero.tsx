import { Square } from "lucide-react";
import { Button } from "@/components/ui/Button";
import { RecordingClock } from "@/components/ui/RecordingClock";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import type { AudioSources } from "@/lib/use-audio-sources";
import type { Recorder } from "@/lib/use-recorder";
import { HeroSource } from "./HeroSource";

const displayClass = "font-extrabold tracking-[-0.05em] text-hero-title text-shadow-hero";

/**
 * Digits are taller than the letters of the word "record", so they are smaller and lower to look as if
 * they were in the same place. The line keeps the height of the word, and nothing else moves.
 */
const clockClass =
  "relative top-1.75 text-clock leading-[calc(var(--text-display)*0.95)] tabular-nums";

/**
 * The same size for both buttons. Each one has its own layer, because the web view may leave
 * pixels of the first around the second when they share one.
 */
const actionClass = "w-38 justify-center will-change-transform";

type HeroProps = {
  headline: string;
  audioSources: AudioSources;
  recorder: Recorder;
  isDictating: boolean;
};

/** Where a recording starts and, while it lasts, where it is followed. */
export function Hero({ headline, audioSources, recorder, isDictating }: HeroProps) {
  const { state, levels, canStart, isStopping, start, stop } = recorder;
  const { t } = useI18n();

  return (
    <section
      aria-label={t.home.hero}
      className="relative h-59 shrink-0 overflow-hidden rounded-xl border border-line-strong bg-hero"
    >
      <div aria-hidden="true" className="absolute inset-0 bg-hero-beams" />
      <div aria-hidden="true" className="hero-dots absolute inset-0" />

      <div className="relative flex h-full items-center gap-8 px-9 py-7">
        <div className="flex w-74 shrink-0 flex-col items-start gap-4">
          {state.status === "recording" ? (
            <>
              <div className="flex flex-col gap-0.5">
                <h1 className="flex items-center gap-3 text-eyebrow tracking-[-0.02em] text-hero-eyebrow">
                  <span
                    aria-hidden="true"
                    className="size-3 animate-record rounded-full bg-record"
                  />
                  {t.home.recording}
                </h1>
                <RecordingClock
                  since={state.startedAtMs}
                  className={cn(displayClass, clockClass)}
                />
              </div>
              <Button
                key="stop"
                size="lg"
                onClick={stop}
                disabled={isStopping}
                className={cn(actionClass, "bg-background/45")}
              >
                <Square size={11} fill="currentColor" aria-hidden="true" className="text-record" />
                {isStopping ? t.common.saving : t.home.stopRecording}
              </Button>
            </>
          ) : (
            <>
              <h1 className="flex flex-col gap-0.5">
                <span className="text-eyebrow tracking-[-0.02em] whitespace-nowrap text-hero-eyebrow">
                  {headline}
                </span>
                <span className={cn(displayClass, "text-display leading-[0.95]")}>{t.home.action}</span>
              </h1>
              <Button
                key="start"
                variant="primary"
                size="lg"
                onClick={start}
                disabled={!canStart}
                className={actionClass}
              >
                <span className="size-2.5 rounded-full bg-primary-foreground" />
                {t.home.startRecording}
              </Button>
            </>
          )}
        </div>

        <ul
          aria-label={t.home.devices}
          className="flex h-full min-w-0 flex-1 flex-col justify-center gap-3"
        >
          <HeroSource
            kind="microphone"
            source={audioSources.microphone}
            state={state}
            levels={levels}
            isLocked={isDictating}
          />
          <HeroSource
            kind="system"
            source={audioSources.system}
            state={state}
            levels={levels}
            isLocked={false}
          />
        </ul>
      </div>
    </section>
  );
}
