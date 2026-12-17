import { invoke } from "@tauri-apps/api/core";
import { Download, LoaderCircle, Mic, Pause, Play, Square } from "lucide-react";
import { useEffect, useState, type RefObject } from "react";
import { Button } from "@/components/ui/Button";
import { LevelMeter } from "@/components/ui/LevelMeter";
import { Waveform } from "@/components/ui/Waveform";
import { cn } from "@/lib/cn";
import { formatDuration } from "@/lib/format-duration";
import { toLoudness } from "@/lib/loudness";
import type { AudioSource } from "@/lib/use-audio-sources";
import { LEVEL_COUNT, type Dictation, type DictationState } from "@/lib/use-dictation";
import { useModelStatus, type ModelStatus } from "@/lib/use-model-download";
import { useTauriEvent } from "@/lib/use-tauri-event";

type Action = "start" | "pause" | "resume" | "download" | "wait";
type Situation = { message: string; action: Action; isBlocked?: boolean };

function describe(
  state: DictationState,
  isRecording: boolean,
  model: ModelStatus | undefined,
  microphone: AudioSource,
  hasText: boolean,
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
  return {
    message: hasText ? "Comece outro ou continue este texto" : "Fale e o texto aparece abaixo",
    action: "start",
    isBlocked: !isReady,
  };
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
    <span
      role="timer"
      aria-label="Tempo de ditado"
      className="text-eyebrow leading-none font-medium tracking-tight tabular-nums"
    >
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

/** The last seconds of the voice, coming in from the right. Keeps the levels to itself too. */
function VoiceWave({ levels, isListening }: { levels: RefObject<number[]>; isListening: boolean }) {
  const [shown, setShown] = useState(() => levels.current);
  useTauriEvent<number>("dictation-level", () => setShown(levels.current));
  const silence = Array<number>(LEVEL_COUNT - shown.length).fill(0);
  return (
    <Waveform
      levels={[...silence, ...shown]}
      className={cn("h-19 min-w-30 flex-1", isListening ? "text-primary" : "text-primary/40")}
    />
  );
}

type DictationPanelProps = {
  dictation: Dictation;
  microphone: AudioSource;
  isRecording: boolean;
};

export function DictationPanel({ dictation, microphone, isRecording }: DictationPanelProps) {
  const { state, levels, start, continueText, pause, resume, finish } = dictation;
  const hasText = dictation.text.trim() !== "";
  const model = useModelStatus();
  const { message, action, isBlocked } = describe(
    state,
    isRecording,
    model,
    microphone,
    hasText,
  );
  const isListening = state.status === "listening";
  const isPaused = state.status === "paused";
  const isIdle = state.status === "idle";

  return (
    <section
      aria-label="Ditado"
      className={cn(
        "flex min-h-28 flex-wrap items-center gap-5 rounded-xl border bg-hero px-5 py-4.5",
        isListening ? "border-primary/35" : "border-line-strong",
      )}
    >
      {action === "start" && (
        <div className="flex shrink-0 items-center gap-2.5">
          <Button variant="primary" size="pill" disabled={isBlocked} onClick={start}>
            <Mic size={17} aria-hidden="true" />
            {hasText ? "Novo ditado" : "Iniciar ditado"}
          </Button>
          {hasText && (
            <Button size="pill" disabled={isBlocked} onClick={continueText}>
              Continuar
            </Button>
          )}
        </div>
      )}
      {(isListening || isPaused) && (
        <div className="flex shrink-0 items-center gap-2.5">
          {isListening ? (
            <Button size="pill" onClick={pause}>
              <Pause size={14} fill="currentColor" aria-hidden="true" />
              Pausar
            </Button>
          ) : (
            <Button variant="primary" size="pill" onClick={resume}>
              <Play size={14} fill="currentColor" aria-hidden="true" />
              Retomar
            </Button>
          )}
          <Button size="pill" onClick={finish}>
            <Square size={11} fill="currentColor" aria-hidden="true" />
            Finalizar
          </Button>
        </div>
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

      <div className={cn("flex min-w-0 flex-col gap-1.5", isIdle ? "flex-1" : "w-48 shrink-0")}>
        <span className="flex items-center gap-2 text-lg font-semibold tabular-nums">
          {(isListening || isPaused) && (
            <span
              aria-hidden="true"
              className={cn(
                "size-2 shrink-0 rounded-full",
                isListening ? "animate-record bg-primary" : "bg-warning",
              )}
            />
          )}
          <span role="status">{message}</span>
        </span>
        <Clock state={state} />
        {microphone.selected && (
          <span className="flex min-w-0 items-center gap-2 text-xs text-muted">
            <span className="truncate">{microphone.selected.name}</span>
            <MicrophoneLevel isListening={isListening} />
          </span>
        )}
      </div>

      {!isIdle && <VoiceWave levels={levels} isListening={isListening} />}
    </section>
  );
}
