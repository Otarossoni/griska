import { Square } from "lucide-react";
import type { ReactNode } from "react";
import { Button } from "@/components/ui/Button";
import { RecordingClock } from "@/components/ui/RecordingClock";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import type { AudioSources } from "@/lib/use-audio-sources";
import type { Recorder } from "@/lib/use-recorder";
import { HeroSource } from "./HeroSource";

const displayClass = "font-extrabold tracking-[-0.05em] text-hero-title text-shadow-hero";

/** Longer than the word "record" in Portuguese, which the column was made for. */
const LONG_WORD = 8;

/**
 * A long word gets smaller in a narrow window, to leave room for the devices. The line keeps its
 * height, and nothing else moves.
 */
const wordClass = (word: string) =>
  cn(
    displayClass,
    "text-display leading-[calc(var(--text-display)*0.95)]",
    word.length >= LONG_WORD &&
      "@max-[880px]:text-display-compact @max-[880px]:leading-[calc(var(--text-display)*0.95)]",
  );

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
const actionClass = "w-full justify-center will-change-transform";

/** As wide as the longest text of both buttons, with its icon. */
function ActionSlot({ children }: { children: ReactNode }) {
  const { t } = useI18n();
  return (
    <div className="grid min-w-38">
      <div
        aria-hidden="true"
        className="invisible flex h-0 flex-col overflow-hidden px-3.5 text-base font-semibold whitespace-nowrap [grid-area:1/1]"
      >
        {[t.home.startRecording, t.home.stopRecording, t.common.saving].map((label) => (
          <span key={label} className="pl-5">
            {label}
          </span>
        ))}
      </div>
      <div className="[grid-area:1/1]">{children}</div>
    </div>
  );
}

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
      className="@container relative h-59 shrink-0 overflow-hidden rounded-xl border border-line-strong bg-hero"
    >
      <div aria-hidden="true" className="absolute inset-0 bg-hero-beams" />
      <div aria-hidden="true" className="hero-dots absolute inset-0" />

      <div className="relative flex h-full items-center gap-8 px-9 py-7">
        {/*
          At least as wide as the word "record" in Portuguese, and wider for a language with a
          longer one. The texts of the idle state are measured in both states, so that the
          devices do not move when a recording starts.
        */}
        <div className="grid min-w-74 shrink-0">
          <div aria-hidden="true" className="invisible flex h-0 flex-col [grid-area:1/1]">
            {Object.values(t.home.readiness).map((readiness) => (
              <span key={readiness} className="text-eyebrow tracking-[-0.02em] whitespace-nowrap">
                {readiness}
              </span>
            ))}
            <span className={wordClass(t.home.action)}>{t.home.action}</span>
          </div>
          <div className="flex flex-col items-start gap-4 [grid-area:1/1]">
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
                <ActionSlot>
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
                </ActionSlot>
              </>
            ) : (
              <>
                <h1 className="flex flex-col gap-0.5">
                  <span className="text-eyebrow tracking-[-0.02em] whitespace-nowrap text-hero-eyebrow">
                    {headline}
                  </span>
                  <span className={wordClass(t.home.action)}>{t.home.action}</span>
                </h1>
                <ActionSlot>
                  <Button
                    key="start"
                    variant="primary"
                    size="lg"
                    onClick={start}
                    disabled={!canStart}
                    className={actionClass}
                  >
                    <span className="size-2.5 shrink-0 rounded-full bg-primary-foreground" />
                    {t.home.startRecording}
                  </Button>
                </ActionSlot>
              </>
            )}
          </div>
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
