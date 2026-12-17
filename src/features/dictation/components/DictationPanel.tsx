import { invoke } from "@tauri-apps/api/core";
import { Download, LoaderCircle, Mic, Pause, Play } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { Button } from "@/components/ui/Button";
import { LevelMeter } from "@/components/ui/LevelMeter";
import { cn } from "@/lib/cn";
import { formatDuration } from "@/lib/format-duration";
import { toLoudness } from "@/lib/loudness";
import type { AudioSource } from "@/lib/use-audio-sources";
import type { Dictation, DictationState } from "@/lib/use-dictation";
import { useModelStatus, type ModelStatus } from "@/lib/use-model-download";
import { useTauriEvent } from "@/lib/use-tauri-event";

type Action = "start" | "pause" | "resume" | "download" | "wait";
type Situation = { message: string; action: Action; isBlocked?: boolean };

function describe(
  state: DictationState,
  isRecording: boolean,
  model: ModelStatus | undefined,
  microphone: AudioSource,
): Situation {
  switch (state.status) {
    case "listening":
      return { message: "Ouvindo", action: "pause" };
    case "paused":
      return { message: "Ditado pausado", action: "resume" };
    case "finishing":
      return { message: "Finalizando transcrição…", action: "wait" };
  }
  if (isRecording) {
    return {
      message: "Finalize a gravação em andamento para usar o ditado.",
      action: "start",
      isBlocked: true,
    };
  }
  switch (model?.status) {
    case "missing":
      return { message: "O modelo de transcrição não foi baixado.", action: "download" };
    case "offline":
      return { message: "Sem conexão. Tentando de novo em breve.", action: "wait" };
    case "downloading":
    case "paused":
      return { message: `Baixando modelo ${Math.floor(model.progress * 100)}%`, action: "wait" };
  }
  if (!microphone.selected && !microphone.isLoading) {
    return {
      message: "Nenhum microfone disponível. Conecte um dispositivo para ditar.",
      action: "start",
      isBlocked: true,
    };
  }
  const isReady = model !== undefined && microphone.selected !== undefined;
  return { message: "Pronto para ditar", action: "start", isBlocked: !isReady };
}

type RoundButtonProps = {
  label: string;
  disabled?: boolean;
  onClick: () => void;
  children: ReactNode;
};

function RoundButton({ label, ...props }: RoundButtonProps) {
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      className="grid size-13 shrink-0 place-items-center rounded-full bg-primary text-primary-foreground transition-colors duration-120 hover:bg-primary-hover disabled:pointer-events-none disabled:opacity-50"
      {...props}
    />
  );
}

/** Time spent listening, without the pauses. */
function Clock({ state }: { state: DictationState }) {
  const [now, setNow] = useState(Date.now);
  const isListening = state.status === "listening";
  useEffect(() => {
    if (!isListening) return;
    const interval = setInterval(() => setNow(Date.now()), 250);
    return () => clearInterval(interval);
  }, [isListening]);

  if (state.status !== "listening" && state.status !== "paused") return null;
  const current = state.status === "listening" ? Math.max(0, now - state.sinceMs) : 0;
  return (
    <span role="timer" aria-label="Tempo de ditado" className="text-2xl font-semibold tabular-nums">
      {formatDuration((state.recordedMs + current) / 1000)}
    </span>
  );
}

/** Keeps the level to itself, because it changes 10 times per second. */
function MicrophoneLevel({ isListening }: { isListening: boolean }) {
  const [peak, setPeak] = useState(0);
  useTauriEvent<number>("dictation-level", setPeak);
  return <LevelMeter isAvailable level={isListening ? toLoudness(peak) : 0} />;
}

type DictationPanelProps = {
  dictation: Dictation;
  microphone: AudioSource;
  isRecording: boolean;
};

export function DictationPanel({ dictation, microphone, isRecording }: DictationPanelProps) {
  const { state, start, pause, resume, finish } = dictation;
  const model = useModelStatus();
  const { message, action, isBlocked } = describe(state, isRecording, model, microphone);
  const isListening = state.status === "listening";

  return (
    <section
      aria-label="Ditado"
      className={cn(
        "flex min-h-23 flex-wrap items-center gap-5 rounded-xl border bg-hero px-5 py-4.5",
        isListening ? "border-primary/35" : "border-line-strong",
      )}
    >
      {action === "start" && (
        <RoundButton label="Iniciar ditado" disabled={isBlocked} onClick={start}>
          <Mic size={22} aria-hidden="true" />
        </RoundButton>
      )}
      {action === "pause" && (
        <RoundButton label="Pausar ditado" onClick={pause}>
          <Pause size={20} fill="currentColor" aria-hidden="true" />
        </RoundButton>
      )}
      {action === "resume" && (
        <RoundButton label="Retomar ditado" onClick={resume}>
          <Play size={20} fill="currentColor" aria-hidden="true" />
        </RoundButton>
      )}
      {action === "wait" && (
        <span className="grid size-13 place-items-center text-primary">
          <LoaderCircle size={26} strokeWidth={2.2} aria-hidden="true" className="animate-spin" />
        </span>
      )}
      {action === "download" && (
        <Button variant="primary" onClick={() => void invoke("retry_model_download")}>
          <Download size={15} aria-hidden="true" />
          Baixar modelo
        </Button>
      )}

      <div className="flex min-w-0 flex-1 flex-col gap-1.25">
        <span role="status" className="text-lg font-semibold tabular-nums">
          {message}
        </span>
        {microphone.selected && (
          <span className="flex min-w-0 items-center gap-2 text-xs text-muted">
            <span className="truncate">{microphone.selected.name}</span>
            <MicrophoneLevel isListening={isListening} />
          </span>
        )}
      </div>

      <Clock state={state} />
      {(action === "pause" || action === "resume") && (
        <Button onClick={finish} className="bg-background/45">
          Finalizar
        </Button>
      )}
    </section>
  );
}
