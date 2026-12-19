import { invoke } from "@tauri-apps/api/core";
import {
  Check,
  LoaderCircle,
  MicOff,
  Pause,
  Play,
  Square,
  SquareArrowOutUpRight,
  X,
  type LucideIcon,
} from "lucide-react";
import { createContext, useContext, useEffect, useRef, useState, type ReactNode } from "react";
import { GriskaMark } from "@/components/layout/GriskaMark";
import { RecordingClock } from "@/components/ui/RecordingClock";
import { syncLanguage, useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import { applyTheme } from "@/lib/theme";
import type { DictationState } from "@/lib/use-dictation";
import type { ActiveRecording, RecorderState } from "@/lib/use-recorder";
import type { PillPosition, Settings } from "@/lib/use-settings";
import { useTauriEvent } from "@/lib/use-tauri-event";
import { PillMeter } from "./PillMeter";

/** Where the pill is in its window, so that it grows away from the edge of the screen. */
const alignments: Record<PillPosition, string> = {
  "top-left": "items-start justify-start px-5",
  top: "items-start justify-center px-5",
  "top-right": "items-start justify-end px-5",
  "bottom-left": "items-end justify-start px-5",
  bottom: "items-end justify-center px-5",
  "bottom-right": "items-end justify-end px-5",
  left: "items-center justify-start",
  right: "items-center justify-end",
};

/** The side of the screen that the pill touches. It then stands, to take little of the width. */
type Side = "left" | "right" | undefined;

const SideContext = createContext<Side>(undefined);

/** How long it waits for something to say after the end. */
const EMPTY_MS = 500;

/** Said for a moment after the end. */
type Outcome = { kind: "saved"; seconds: number } | { kind: "copied" };

/** What is in progress, in a corner of the screen while the main window is out of sight. */
export function Pill() {
  const { t } = useI18n();
  const [settings, setSettings] = useState<Settings>();
  const position = settings?.pillPosition ?? "bottom-right";
  const side: Side = position === "left" || position === "right" ? position : undefined;
  const [recorder, setRecorder] = useState<RecorderState>({ status: "idle" });
  const [dictation, setDictation] = useState<DictationState>({ status: "idle" });
  const [outcome, setOutcome] = useState<Outcome>();
  const [isAsking, setIsAsking] = useState(false);
  const [isStopping, setIsStopping] = useState(false);

  useTauriEvent<Settings>("settings-changed", (next) => {
    setSettings(next);
    applyTheme(next.theme);
    void syncLanguage(next.language);
  });
  useTauriEvent<RecorderState>("recorder-state", (next) => {
    setRecorder(next);
    if (next.status === "idle") setIsAsking(false);
    else setOutcome(undefined);
  });
  useTauriEvent<DictationState>("dictation-state", (next) => {
    setDictation(next);
    if (next.status !== "idle") setOutcome(undefined);
  });
  useTauriEvent<number>("recording-saved", (seconds) => setOutcome({ kind: "saved", seconds }));
  // The main window copies the text.
  useTauriEvent("dictation-completed", () => setOutcome({ kind: "copied" }));
  useEffect(() => {
    void invoke<Settings>("get_settings").then(setSettings);
    void invoke<RecorderState>("get_recorder_state").then(setRecorder);
    void invoke<DictationState>("get_dictation_state").then(setDictation);
  }, []);

  async function stopRecording() {
    setIsAsking(false);
    setIsStopping(true);
    try {
      await invoke("stop_recording");
    } finally {
      setIsStopping(false);
    }
  }

  const openApp = (
    <PillButton
      icon={SquareArrowOutUpRight}
      label={t.pill.open}
      onClick={() => void invoke("show_window")}
    />
  );

  function renderContent(): ReactNode {
    if (isStopping) {
      return (
        <PillShell dotClassName="fill-primary">
          <LoaderCircle size={14} aria-hidden="true" className="animate-spin text-primary" />
          <PillMessage>{t.common.saving}</PillMessage>
        </PillShell>
      );
    }

    if (recorder.status === "recording") {
      if (isAsking && side) {
        return (
          <PillShell dotClassName="animate-record fill-record">
            <PillButton
              icon={Check}
              label={t.window.stopRecording.confirm}
              onClick={() => void stopRecording()}
              className="bg-record text-white hover:bg-record hover:brightness-110"
            />
            {/* Last, under the pointer that has just asked to stop. */}
            <PillButton
              icon={X}
              label={t.window.stopRecording.cancel}
              onClick={() => setIsAsking(false)}
            />
          </PillShell>
        );
      }
      if (isAsking) {
        return (
          <PillShell dotClassName="animate-record fill-record" className="pr-1.25">
            <span className="font-semibold">{t.window.stopRecording.title}</span>
            <button
              type="button"
              onClick={() => void stopRecording()}
              className="h-6.5 rounded-full bg-record px-2.5 text-xs font-semibold text-white hover:brightness-110"
            >
              {t.recordingBar.stop}
            </button>
            <button
              type="button"
              onClick={() => setIsAsking(false)}
              className="h-6.5 rounded-full border border-foreground/17 px-2.5 text-xs font-medium hover:bg-foreground/10"
            >
              {t.common.cancel}
            </button>
          </PillShell>
        );
      }
      const isPaused = recorder.sinceMs === null;
      return (
        <PillShell
          dotClassName={isPaused ? "fill-warning" : "animate-record fill-record"}
          controls={
            <>
              <PillButton
                icon={isPaused ? Play : Pause}
                isFilled
                label={isPaused ? t.recordingBar.resume : t.recordingBar.pause}
                onClick={() => void invoke(isPaused ? "resume_recording" : "pause_recording")}
              />
              <PillButton
                icon={Square}
                isFilled
                label={t.recordingBar.stop}
                onClick={() => (settings?.confirmStop ? setIsAsking(true) : void stopRecording())}
                className="bg-record text-white hover:bg-record hover:brightness-110"
              />
              {openApp}
            </>
          }
        >
          <RecordingClock
            recording={recorder}
            isStacked={side !== undefined}
            className={clockClass(isPaused)}
          />
          <RecordingLevels recording={recorder} />
        </PillShell>
      );
    }

    if (dictation.status === "finishing") {
      return (
        <PillShell dotClassName="fill-primary">
          <LoaderCircle size={14} aria-hidden="true" className="animate-spin text-primary" />
          <PillMessage>{t.dictation.finishing}</PillMessage>
        </PillShell>
      );
    }

    if (dictation.status === "listening" || dictation.status === "paused") {
      const isPaused = dictation.status === "paused";
      const sinceMs = dictation.status === "listening" ? dictation.sinceMs : null;
      return (
        <PillShell
          dotClassName={isPaused ? "fill-warning" : "fill-primary"}
          controls={
            <>
              <PillButton
                icon={isPaused ? Play : Pause}
                isFilled
                label={isPaused ? t.dictation.resume : t.dictation.pause}
                onClick={() => void invoke(isPaused ? "resume_dictation" : "pause_dictation")}
              />
              <PillButton
                icon={Check}
                label={t.dictation.finish}
                onClick={() => void invoke("finish_dictation")}
                className="bg-primary text-primary-foreground hover:bg-primary-hover"
              />
              {openApp}
            </>
          }
        >
          <span className={cn(
              "text-xs font-semibold",
              isPaused ? "text-warning" : "text-primary",
              // The color of the dot tells it.
              side && "sr-only",
            )}>
            {isPaused ? t.dictation.paused : t.dictation.listening}
          </span>
          <RecordingClock
            recording={{ recordedMs: dictation.recordedMs, sinceMs }}
            label={t.dictation.clock}
            isStacked={side !== undefined}
            className={clockClass(isPaused)}
          />
          <PillMeter<number>
            event="dictation-level"
            toPeak={(peak) => peak}
            isPaused={isPaused}
            className="bg-primary"
          />
        </PillShell>
      );
    }

    if (outcome) {
      return (
        <PillShell dotClassName="fill-primary">
          {outcome.kind === "saved" && (
            <RecordingClock
              recording={{ recordedMs: outcome.seconds * 1000, sinceMs: null }}
              isStacked={side !== undefined}
              className={clockClass(false)}
            />
          )}
          <span
            aria-hidden="true"
            className="grid size-5 place-items-center rounded-full bg-primary text-primary-foreground"
          >
            <Check size={12} strokeWidth={3} />
          </span>
          <PillMessage>{outcome.kind === "saved" ? t.pill.saved : t.dictation.copied}</PillMessage>
        </PillShell>
      );
    }
    return null;
  }

  // Nothing in the wrong place while the settings load.
  const content = settings && renderContent();
  // As after a discarded recording. The window is still there, and would take the clicks.
  const isEmpty = settings !== undefined && !content;
  useEffect(() => {
    if (!isEmpty) return;
    const timer = window.setTimeout(() => void invoke("dismiss_pill"), EMPTY_MS);
    return () => window.clearTimeout(timer);
  }, [isEmpty]);

  return (
    <SideContext value={side}>
      <main className={cn("flex h-full py-5", alignments[position])}>{content}</main>
    </SideContext>
  );
}

function clockClass(isPaused: boolean): string {
  return cn(
    "text-md font-medium tabular-nums",
    isPaused && "animate-[record_2.4s_ease-in-out_infinite] text-warning",
  );
}

function RecordingLevels({ recording }: { recording: ActiveRecording }) {
  const { t } = useI18n();
  const side = useContext(SideContext);
  const microphone = recording.sources.find(({ kind }) => kind === "microphone");
  const kind = microphone && !microphone.isLost ? "microphone" : "system";
  return (
    <>
      {microphone?.isLost && (
        <span
          title={t.pill.noMicrophone}
          className="flex items-center gap-1 text-2xs font-medium text-warning"
        >
          <MicOff size={13} strokeWidth={2.2} aria-hidden="true" />
          <span className={cn(side && "sr-only")}>{t.pill.noMicrophone}</span>
        </span>
      )}
      <PillMeter<Record<"microphone" | "system", number | null>>
        key={kind}
        event="recorder-levels"
        toPeak={(peaks) => peaks[kind] ?? 0}
        isPaused={recording.sinceMs === null}
        className={kind === "microphone" ? "bg-primary" : "bg-system"}
      />
    </>
  );
}

/** Standing, there is no room for it, and the icon next to it is enough. */
function PillMessage({ children }: { children: string }) {
  const side = useContext(SideContext);
  return <span className={cn("font-medium", side && "sr-only")}>{children}</span>;
}

type PillShellProps = {
  /** Of the dot in the mark, which tells the state. */
  dotClassName: string;
  /** Revealed under the pointer. */
  controls?: ReactNode;
  className?: string;
  children: ReactNode;
};

function PillShell({ dotClassName, controls, className, children }: PillShellProps) {
  const ref = useRef<HTMLDivElement>(null);
  const [isOpen, setIsOpen] = useState(false);
  const side = useContext(SideContext);
  const isStanding = side !== undefined;
  // On Linux, where the events of the page are not enough.
  useTauriEvent<boolean>("pill-pointer", setIsOpen);

  useEffect(() => {
    const element = ref.current;
    if (!element) return;
    const report = () => {
      const { x, y, width, height } = element.getBoundingClientRect();
      void invoke("set_pill_area", { area: { x, y, width, height } });
    };
    const observer = new ResizeObserver(report);
    observer.observe(element);
    window.addEventListener("resize", report);
    return () => {
      observer.disconnect();
      window.removeEventListener("resize", report);
    };
    // It may move without changing its size.
  }, [side]);

  return (
    <div
      ref={ref}
      onPointerEnter={() => setIsOpen(true)}
      onPointerLeave={() => setIsOpen(false)}
      className={cn(
        "flex shrink-0 items-center gap-2.25 rounded-[18px] border border-foreground/10 bg-background/94 text-sm whitespace-nowrap text-foreground shadow-pill",
        isStanding ? "w-10 flex-col py-3" : "h-9 w-max pr-3 pl-2.5",
        side === "left" && "rounded-l-none border-l-0",
        side === "right" && "rounded-r-none border-r-0",
        className,
      )}
    >
      <GriskaMark dotClassName={dotClassName} />
      {children}
      {controls && (
        <div
          inert={!isOpen}
          className={cn(
            "grid transition-[grid-template-columns,grid-template-rows,opacity,margin] duration-200 ease-out",
            isStanding
              ? isOpen
                ? "-mb-1.5 grid-rows-[1fr]"
                : "-mt-2.25 grid-rows-[0fr] opacity-0"
              : isOpen
                ? "-mr-2 grid-cols-[1fr]"
                : "-ml-2.25 grid-cols-[0fr] opacity-0",
          )}
        >
          <div
            className={cn(
              "flex min-h-0 min-w-0 items-center gap-0.5 overflow-hidden",
              isStanding && "flex-col",
            )}
          >
            <span
              aria-hidden="true"
              className={cn(
                "shrink-0 bg-foreground/15",
                isStanding ? "mb-1.5 h-px w-4.5" : "mr-1.5 h-4.5 w-px",
              )}
            />
            {controls}
          </div>
        </div>
      )}
    </div>
  );
}

type PillButtonProps = {
  icon: LucideIcon;
  isFilled?: boolean;
  label: string;
  onClick: () => void;
  className?: string;
};

function PillButton({ icon: Icon, isFilled = false, label, onClick, className }: PillButtonProps) {
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      onClick={onClick}
      className={cn(
        "grid size-7 shrink-0 place-items-center rounded-full hover:bg-foreground/10",
        className,
      )}
    >
      <Icon
        size={Icon === Square ? 10 : 13}
        strokeWidth={2.2}
        fill={isFilled ? "currentColor" : "none"}
        aria-hidden="true"
      />
    </button>
  );
}
