import { Button } from "@/components/ui/Button";
import type { Recorder } from "@/lib/use-recorder";
import { HeroArtwork } from "./HeroArtwork";

type HeroProps = {
  headline: string;
  recorder: Recorder;
};

export function Hero({ headline, recorder }: HeroProps) {
  return (
    <section className="relative h-59 shrink-0 overflow-hidden rounded-xl border border-line-strong bg-hero">
      <div aria-hidden="true" className="absolute inset-0 bg-hero-beams" />
      <div aria-hidden="true" className="hero-dots absolute inset-0" />
      <HeroArtwork />

      <div className="relative flex h-full max-w-140 flex-col justify-center gap-4 px-9 py-7">
        <h1 className="flex flex-col gap-0.5">
          <span className="text-eyebrow tracking-[-0.02em] text-hero-eyebrow">
            {headline}
          </span>
          <span className="text-display leading-[0.95] font-extrabold tracking-[-0.05em] text-hero-title text-shadow-hero">
            gravar
          </span>
        </h1>

        <div className="flex flex-wrap gap-2">
          <Button
            variant="primary"
            size="lg"
            onClick={recorder.start}
            disabled={!recorder.canStart}
          >
            <span className="size-2.5 rounded-full bg-primary-foreground" />
            Iniciar gravação
          </Button>
          <Button size="lg" aria-disabled="true" className="bg-background/45">
            Configurar dispositivos
          </Button>
        </div>
      </div>
    </section>
  );
}
