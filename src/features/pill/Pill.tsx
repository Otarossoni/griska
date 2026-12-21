import { invoke } from "@tauri-apps/api/core";
import {
  Check,
  Circle,
  LoaderCircle,
  Mic,
  MicOff,
  Pause,
  Play,
  Square,
  SquareArrowOutUpRight,
  TriangleAlert,
  Volume2,
  VolumeOff,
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
import type { ActiveRecording, RecorderState, SourceStatus } from "@/lib/use-recorder";
import type { PillPosition, Settings } from "@/lib/use-settings";
import { useTauriEvent } from "@/lib/use-tauri-event";
import { PillMeter } from "./PillMeter";

/**
 * On Linux, the window is larger than the pill and lets the clicks around it through. Elsewhere it
 * would take them, so it has the size of the pill, without room for the shadow.
 */
const isLinux = navigator.userAgent.includes("Linux");

/** Where the pill is in its window, so that it grows away from the edge of the screen. */
const alignments: Record<PillPosition, string> = {
  "top-left": "items-start justify-start",
  top: "items-start justify-center",
  "top-right": "items-start justify-end",
  "bottom-left": "items-end justify-start",
  bottom: "items-end justify-center",
  "bottom-right": "items-end justify-end",
  left: "items-center justify-start",
  right: "items-center justify-end",
};

/** The side of the screen that the pill touches. It then stands, to take little of the width. */
type Side = "left" | "right" | undefined;

const SideContext = createContext<Side>(undefined);

/** Whether the pointer is over the pill, which shows its buttons. */
const PointerContext = createContext<{ isInside: boolean; follow: (isInside: boolean) => void }>({
  isInside: false,
  follow: () => {},
});

/**
 * On Linux, the system tells when the pointer comes and goes. The page misses it leaving, and may
 * even see it come back when the content changes.
 */
const isPointerFromSystem = isLinux;

/** How long it waits for something to say after the end. */
const EMPTY_MS = 500;

/** Said for a moment after the end. */
type Outcome =
  | { kind: "saved"; id: string; seconds: number }
  | { kind: "copied" }
  | { kind: "failed"; message: string; isUrgent: boolean };

const OUTCOME_MS = 3000;
/** There is more to read. */
const FAILURE_MS = 8000;
/** It takes the place of the buttons of what is in progress. */
const URGENT_FAILURE_MS = 4000;
/** If nothing says that it started or failed. */
const LONGEST_START_MS = 15_000;
/** The second click of a double one, when starting, lands on a button that has just appeared. */
const DOUBLE_CLICK_MS = 700;

/** What is in progress, in a corner of the screen, or the buttons to start something. */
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
  const [isStarting, setIsStarting] = useState(false);
  const startedAt = useRef(0);
  const [isPointerInside, setIsPointerInside] = useState(false);
  useTauriEvent<boolean>("pill-pointer", setIsPointerInside);

  useTauriEvent<Settings>("settings-changed", (next) => {
    setSettings(next);
    applyTheme(next.theme);
    void syncLanguage(next.language);
  });
  useTauriEvent<RecorderState>("recorder-state", (next) => {
    setRecorder(next);
    if (next.status === "idle") {
      setIsAsking(false);
      return;
    }
    setOutcome(undefined);
    setIsStarting(false);
  });
  useTauriEvent<DictationState>("dictation-state", (next) => {
    setDictation(next);
    if (next.status === "idle") return;
    setOutcome(undefined);
    setIsStarting(false);
  });
  useTauriEvent<[id: string, seconds: number]>("recording-saved", ([id, seconds]) =>
    setOutcome({ kind: "saved", id, seconds }),
  );
  // The main window copies the text.
  useTauriEvent("dictation-completed", () => setOutcome({ kind: "copied" }));
  function fail(message: string, isUrgent: boolean) {
    setIsStarting(false);
    setOutcome({ kind: "failed", message, isUrgent });
  }
  useTauriEvent<string>("notice", (message) => fail(message, false));
  /** The answer to something that the user has just asked for. */
  const failNow = (message: string) => fail(message, true);
  useTauriEvent<string>("pill-failed", failNow);
  const isBusy = recorder.status !== "idle" || dictation.status !== "idle";
  useEffect(() => {
    // It stays under the pointer, which may be on the way to a button.
    if (!outcome || (isPointerInside && !isBusy)) return;
    const failureMs = isBusy ? URGENT_FAILURE_MS : FAILURE_MS;
    const timer = window.setTimeout(
      () => {
        setOutcome(undefined);
        void invoke("dismiss_pill");
      },
      outcome.kind === "failed" ? failureMs : OUTCOME_MS,
    );
    return () => window.clearTimeout(timer);
  }, [outcome, isPointerInside, isBusy]);
  useEffect(() => {
    if (!isStarting) return;
    const timer = window.setTimeout(() => setIsStarting(false), LONGEST_START_MS);
    return () => window.clearTimeout(timer);
  }, [isStarting]);
  useEffect(() => {
    void invoke<Settings>("get_settings").then(setSettings);
    void invoke<boolean>("is_pointer_on_pill").then(setIsPointerInside);
    void invoke<RecorderState>("get_recorder_state").then(setRecorder);
    void invoke<DictationState>("get_dictation_state").then(setDictation);
  }, []);

  async function stopRecording() {
    setIsAsking(false);
    setIsStopping(true);
    try {
      await invoke("stop_recording_from_pill");
    } finally {
      setIsStopping(false);
    }
  }

  function start(command: "record_from_pill" | "dictate_from_pill") {
    startedAt.current = Date.now();
    setOutcome(undefined);
    setIsStarting(true);
    void invoke(command);
  }

  /** For the buttons that take the place of those that start. */
  function unlessDoubleClick(action: () => void) {
    return () => {
      if (Date.now() - startedAt.current > DOUBLE_CLICK_MS) action();
    };
  }

  /** For what may fail. The main window does not know of it. */
  function ask(command: string, args?: Record<string, unknown>) {
    invoke(command, args).catch((error: unknown) => failNow(String(error)));
  }

  function renderOpen(action: () => void) {
    return <PillButton icon={SquareArrowOutUpRight} label={t.pill.open} onClick={action} />;
  }
  const openApp = renderOpen(() => void invoke("show_window"));
  const openDictation = renderOpen(() => void invoke("open_dictation_from_pill"));

  /** Also next to what has just ended, to start again at once. */
  function renderStart(open: ReactNode): ReactNode {
    if (settings?.pillMode !== "always") return open;
    return (
      <>
        <PillButton
          icon={Circle}
          isFilled
          label={t.pill.record}
          onClick={() => start("record_from_pill")}
          className="text-record"
        />
        <PillButton
          icon={Mic}
          label={t.pill.dictate}
          onClick={() => start("dictate_from_pill")}
        />
        {open}
      </>
    );
  }

  function renderFailure(message: string): ReactNode {
    return (
      <PillShell dotClassName="fill-warning" controls={isBusy ? openApp : renderStart(openApp)}>
        <span
          role="alert"
          title={message}
          className="flex min-w-0 items-center gap-1.5 text-warning"
        >
          <TriangleAlert size={14} aria-hidden="true" className="shrink-0" />
          <span className={cn("max-w-80 truncate font-medium", side && "sr-only")}>
            {message}
          </span>
        </span>
      </PillShell>
    );
  }

  function renderContent(): ReactNode {
    if (isStopping) {
      return (
        <PillShell dotClassName="fill-primary">
          <LoaderCircle size={14} aria-hidden="true" className="animate-spin text-primary" />
          <PillMessage>{t.common.saving}</PillMessage>
        </PillShell>
      );
    }

    if (outcome?.kind === "failed" && outcome.isUrgent) return renderFailure(outcome.message);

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
              {recorder.sources
                .filter(({ isLost }) => !isLost)
                .map(({ kind, isMuted }) => {
                  const { name } = t.audioSources[kind];
                  return (
                    <PillButton
                      key={kind}
                      icon={(isMuted ? sourceOffIcons : sourceIcons)[kind]}
                      label={isMuted ? t.recordingBar.turnOn(name) : t.recordingBar.turnOff(name)}
                      onClick={unlessDoubleClick(() =>
                        ask("mute_source", { kind, muted: !isMuted }),
                      )}
                      className={isMuted ? "text-warning" : undefined}
                    />
                  );
                })}
              <PillButton
                icon={isPaused ? Play : Pause}
                isFilled
                label={isPaused ? t.recordingBar.resume : t.recordingBar.pause}
                onClick={unlessDoubleClick(
                  () => ask(isPaused ? "resume_recording" : "pause_recording"),
                )}
              />
              <PillButton
                icon={Square}
                isFilled
                label={t.recordingBar.stop}
                onClick={unlessDoubleClick(() =>
                  settings?.confirmStop ? setIsAsking(true) : void stopRecording(),
                )}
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
                onClick={unlessDoubleClick(
                  () => ask(isPaused ? "resume_dictation" : "pause_dictation"),
                )}
              />
              <PillButton
                icon={Check}
                label={t.dictation.finish}
                onClick={unlessDoubleClick(() => void invoke("finish_dictation_from_pill"))}
                className="bg-primary text-primary-foreground hover:bg-primary-hover"
              />
              {openDictation}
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

    if (isStarting) {
      return (
        <PillShell dotClassName="fill-primary">
          <LoaderCircle size={14} aria-hidden="true" className="animate-spin text-primary" />
          <PillMessage>{t.pill.starting}</PillMessage>
        </PillShell>
      );
    }

    if (outcome?.kind === "failed") return renderFailure(outcome.message);

    if (outcome) {
      return (
        <PillShell
          dotClassName="fill-primary"
          controls={renderStart(
            outcome.kind === "saved"
              ? renderOpen(() => void invoke("open_recording_from_pill", { id: outcome.id }))
              : openDictation,
          )}
        >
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
    if (settings?.pillMode !== "always") return null;
    return (
      <PillShell
        dotClassName="fill-record"
        className={side ? undefined : "px-2.25"}
        controls={renderStart(openApp)}
      />
    );
  }

  // Nothing in the wrong place while the settings load.
  const content = settings && renderContent();
  // As after a discarded recording. The window is still there, and would take the clicks.
  const isEmpty = settings !== undefined && !content;
  useEffect(() => {
    if (!isEmpty) return;
    // Nothing tells that the pointer left something that is gone.
    setIsPointerInside(false);
    const timer = window.setTimeout(() => void invoke("dismiss_pill"), EMPTY_MS);
    return () => window.clearTimeout(timer);
  }, [isEmpty]);

  return (
    <SideContext value={side}>
      <PointerContext value={{ isInside: isPointerInside, follow: setIsPointerInside }}>
        <main
          className={cn(
            "flex h-full",
            alignments[position],
            isLinux && "py-5",
            isLinux && !side && "px-5",
          )}
        >
          {content}
        </main>
      </PointerContext>
    </SideContext>
  );
}

const sourceIcons = { microphone: Mic, system: Volume2 };
const sourceOffIcons = { microphone: MicOff, system: VolumeOff };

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
  const { isInside } = useContext(PointerContext);
  // Under the pointer, the buttons already tell it. Here it would move them, and a second click
  // would land on the wrong one.
  const offSources = isInside
    ? []
    : recording.sources.filter(({ isLost, isMuted }) => isMuted && !isLost);
  const canHear = (source: SourceStatus) => !source.isLost && !source.isMuted;
  const kind = microphone && canHear(microphone) ? "microphone" : "system";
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
      {offSources.map((source) => {
        const Icon = sourceOffIcons[source.kind];
        const label = `${t.audioSources[source.kind].name}: ${t.common.off}`;
        return (
          <span key={source.kind} title={label} className="text-warning">
            <Icon size={13} strokeWidth={2.2} aria-hidden="true" />
            <span className="sr-only">{label}</span>
          </span>
        );
      })}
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
  children?: ReactNode;
};

function PillShell({ dotClassName, controls, className, children }: PillShellProps) {
  const ref = useRef<HTMLDivElement>(null);
  const { isInside: isOpen, follow } = useContext(PointerContext);
  const side = useContext(SideContext);
  const isStanding = side !== undefined;
  const followPointer = (isInside: boolean) => {
    if (!isPointerFromSystem) follow(isInside);
  };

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
      onPointerEnter={() => followPointer(true)}
      onPointerLeave={() => followPointer(false)}
      className={cn(
        "flex shrink-0 items-center gap-2.25 rounded-[18px] border border-foreground/10 bg-background/94 text-sm whitespace-nowrap text-foreground",
        isLinux && "shadow-pill",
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
            "grid duration-200 ease-out",
            // Elsewhere the window follows the size of the pill a little late, and would cut it at
            // each step. In a single one, only the controls fade in.
            isLinux
              ? "transition-[grid-template-columns,grid-template-rows,opacity,margin]"
              : "transition-opacity",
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
