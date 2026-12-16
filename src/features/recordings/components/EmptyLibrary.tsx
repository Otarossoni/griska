import { Button } from "@/components/ui/Button";
import type { Recorder } from "@/lib/use-recorder";

export function EmptyLibrary({ recorder }: { recorder: Recorder }) {
  return (
    <div className="relative flex flex-col items-center gap-3 overflow-hidden rounded-xl border border-line bg-empty-library px-6 pt-16 pb-18 text-center">
      <div aria-hidden="true" className="empty-dots absolute inset-0" />
      <svg width="200" height="48" viewBox="0 0 220 56" aria-hidden="true" className="relative">
        <path d="M0 28h220" className="stroke-line-strong" />
        <path
          d="M84 28h6l4-10 6 22 6-30 6 34 6-22 4 6h14"
          fill="none"
          strokeWidth="2"
          strokeLinecap="round"
          strokeLinejoin="round"
          className="stroke-primary"
        />
        <circle cx="84" cy="28" r="3" className="fill-record" />
      </svg>
      <h2 className="relative text-3xl font-bold tracking-[-0.02em]">Sua biblioteca está vazia</h2>
      <p className="relative max-w-105 text-md leading-[1.55] text-muted">
        As reuniões que você gravar aparecem aqui, salvas apenas neste computador.
      </p>
      <Button
        variant="primary"
        size="lg"
        onClick={recorder.start}
        disabled={!recorder.canStart}
        className="relative mt-1.5"
      >
        Iniciar primeira gravação
      </Button>
    </div>
  );
}
