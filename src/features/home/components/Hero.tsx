import { Pause, Play, Square, Trash2 } from "lucide-react";
import type { ReactNode } from "react";
import { Button } from "@/components/ui/Button";
import { EditableTitle } from "@/components/ui/EditableTitle";
import { RecordingClock } from "@/components/ui/RecordingClock";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import { formatBytes } from "@/lib/format-bytes";
import type { AudioSources } from "@/lib/use-audio-sources";
import type { ActiveRecording, Recorder } from "@/lib/use-recorder";
import { useRecordedMs } from "@/lib/use-recorded-ms";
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

/** The state and the name of the recording, as high as the line that they replace. */
const nameClass = "flex h-9 w-74 flex-col";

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

/** Its own component, because it changes 4 times per second. */
export function RecordingSize({ recording }: { recording: ActiveRecording }) {
  const { t } = useI18n();
  const bytes = (useRecordedMs(recording) / 1000) * recording.bytesPerSecond;
  const help = t.home.sizeHelp[recording.format];
  return (
    <span title={help} className="flex items-center gap-2 text-hero-eyebrow/70 tabular-nums">
      <span aria-hidden="true">·</span>
      {recording.format.toUpperCase()} · {formatBytes(bytes)}
      <span className="sr-only">{help}</span>
    </span>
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
  const { state, levels, canStart, isStopping, isEnding, start, stop } = recorder;
  const { t } = useI18n();
  const isPaused = state.status === "recording" && state.sinceMs === null;
  const PauseIcon = isPaused ? Play : Pause;
  const pauseLabel = isPaused ? t.recordingBar.resume : t.recordingBar.pause;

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
                  <div className={nameClass}>
                    <div className="flex items-center gap-2 text-xs leading-4">
                      <h1
                        className={cn(
                          "flex items-center gap-2",
                          isPaused ? "text-warning" : "text-hero-eyebrow",
                        )}
                      >
                        <span
                          aria-hidden="true"
                          className={cn(
                            "size-2 rounded-full",
                            isPaused ? "bg-warning" : "animate-record bg-record",
                          )}
                        />
                        {isPaused ? t.recordingBar.paused : t.home.recording}
                      </h1>
                      <RecordingSize recording={state} />
                    </div>
                    <EditableTitle
                      key={`${state.id} ${state.title}`}
                      title={state.title}
                      onRename={recorder.rename}
                      className="text-xl leading-5 font-semibold"
                    />
                  </div>
                  <RecordingClock
                    recording={state}
                    className={cn(displayClass, clockClass)}
                  />
                </div>
                <div className="flex gap-2">
                  <ActionSlot>
                    <Button
                      key="stop"
                      size="lg"
                      onClick={stop}
                      disabled={isEnding}
                      className={cn(actionClass, "bg-background/45")}
                    >
                      <Square size={11} fill="currentColor" aria-hidden="true" className="text-record" />
                      {isStopping ? t.common.saving : t.home.stopRecording}
                    </Button>
                  </ActionSlot>
                  <Button
                    size="iconLg"
                    variant={isPaused ? "primary" : "outline"}
                    aria-label={pauseLabel}
                    title={pauseLabel}
                    onClick={isPaused ? recorder.resume : recorder.pause}
                    disabled={isEnding}
                    className={isPaused ? undefined : "bg-background/45"}
                  >
                    <PauseIcon size={15} fill="currentColor" aria-hidden="true" />
                  </Button>
                  <Button
                    size="iconLg"
                    aria-label={t.home.discardRecording}
                    title={t.home.discardRecording}
                    onClick={recorder.discard}
                    disabled={isEnding}
                    className="bg-background/45 text-record-soft"
                  >
                    <Trash2 size={15} strokeWidth={1.75} aria-hidden="true" />
                  </Button>
                </div>
              </>
            ) : (
              <>
                <h1 className="flex flex-col gap-0.5">
                  <span className="text-eyebrow tracking-[-0.02em] whitespace-nowrap text-hero-eyebrow">
                    {headline}
                  </span>
                  <span className={wordClass(t.home.action)}>{t.home.action}</span>
                </h1>
                <div className="flex gap-2">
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
                  {/* The room of the two buttons that a recording has after the first. */}
                  <div aria-hidden="true" className="w-21 shrink-0" />
                </div>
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
            onMute={(muted) => recorder.setMuted("microphone", muted)}
            isEnding={isEnding}
          />
          <HeroSource
            kind="system"
            source={audioSources.system}
            state={state}
            levels={levels}
            isLocked={false}
            onMute={(muted) => recorder.setMuted("system", muted)}
            isEnding={isEnding}
          />
        </ul>
      </div>
    </section>
  );
}
