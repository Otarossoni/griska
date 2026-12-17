import { Square } from "lucide-react";
import { Button } from "@/components/ui/Button";
import { RecordingClock } from "@/components/ui/RecordingClock";
import type { AudioSources } from "@/lib/use-audio-sources";
import type { Recorder } from "@/lib/use-recorder";
import { HeroSource } from "./HeroSource";

const displayClass =
  "text-display leading-[0.95] font-extrabold tracking-[-0.05em] text-hero-title text-shadow-hero";

type HeroProps = {
  headline: string;
  audioSources: AudioSources;
  recorder: Recorder;
  isDictating: boolean;
};

/** Where a recording starts and, while it lasts, where it is followed. */
export function Hero({ headline, audioSources, recorder, isDictating }: HeroProps) {
  const { state, levels, canStart, isStopping, start, stop } = recorder;

  return (
    <section
      aria-label="Gravação"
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
                  Gravando
                </h1>
                <RecordingClock
                  since={state.startedAtMs}
                  className={`${displayClass} tabular-nums`}
                />
              </div>
              <Button size="lg" onClick={stop} disabled={isStopping} className="bg-background/45">
                <Square size={11} fill="currentColor" aria-hidden="true" className="text-record" />
                {isStopping ? "Salvando…" : "Parar gravação"}
              </Button>
            </>
          ) : (
            <>
              <h1 className="flex flex-col gap-0.5">
                <span className="text-eyebrow tracking-[-0.02em] whitespace-nowrap text-hero-eyebrow">
                  {headline}
                </span>
                <span className={displayClass}>gravar</span>
              </h1>
              <Button variant="primary" size="lg" onClick={start} disabled={!canStart}>
                <span className="size-2.5 rounded-full bg-primary-foreground" />
                Iniciar gravação
              </Button>
            </>
          )}
        </div>

        <ul
          aria-label="Dispositivos de áudio"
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
