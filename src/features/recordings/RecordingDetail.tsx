import * as Tabs from "@radix-ui/react-tabs";
import { invoke } from "@tauri-apps/api/core";
import { useEffect, useMemo, useRef, useState } from "react";
import { ConfirmDialog } from "@/components/ui/ConfirmDialog";
import { EditableTitle } from "@/components/ui/EditableTitle";
import { Waveform } from "@/components/ui/Waveform";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import { formatBytes } from "@/lib/format-bytes";
import { formatDuration } from "@/lib/format-duration";
import { formatFullDate } from "@/lib/format-recorded-at";
import { recordingKey } from "@/lib/key-target";
import { recordingBadge, recordingTone, type Recording } from "@/lib/recording";
import { useTranscriptSearch } from "@/lib/transcript-search";
import { useObsidianNote } from "@/lib/use-obsidian-note";
import { useFolderAction } from "@/lib/use-folder-action";
import { usePlayer } from "@/lib/use-player";
import { type Provider, useSummary } from "@/lib/use-summary";
import { useTranscription } from "@/lib/use-transcription";
import { useWaveforms } from "@/lib/use-waveforms";
import { FileInfoDialog } from "./components/FileInfoDialog";
import { MiniPlayer } from "./components/MiniPlayer";
import { Player } from "./components/Player";
import { RecordingMenu } from "./components/RecordingMenu";
import { SummaryView } from "./components/SummaryView";
import { TrackList } from "./components/TrackList";
import { TranscribeButton } from "./components/TranscribeButton";
import { TranscriptToolbar } from "./components/TranscriptToolbar";
import { TranscriptView } from "./components/TranscriptView";
import type { Notify } from "@/lib/notices";

type RecordingDetailProps = {
  recording: Recording;
  /** Whether it cannot be played, because the microphone is in use. */
  isPlayerLocked: boolean;
  /** `null` when Obsidian is not connected. */
  obsidianVault: string | null;
  /** `null` when no one is connected. */
  summaryProvider: Provider | null;
  onOpenIntegrations: () => void;
  onBack: () => void;
  /** A problem, unless a copy says it worked. */
  onError: Notify;
};

export function RecordingDetail({
  recording,
  isPlayerLocked,
  obsidianVault,
  summaryProvider,
  onOpenIntegrations,
  onBack,
  onError,
}: RecordingDetailProps) {
  const { t } = useI18n();
  const texts = t.recording;
  const { id, title, state, warnings } = recording;
  /** Asked once each time it is opened. The damage may only be found afterwards. */
  const [isKept, setIsKept] = useState(false);
  const isConverting = state === "converting";
  const badge = recordingBadge(recording);
  const player = usePlayer(id, onError);
  const waveforms = useWaveforms(id);
  const transcription = useTranscription(recording, onError);
  const transcriptRef = useRef<HTMLElement>(null);
  const [tab, setTab] = useState("transcript");
  const tabsRef = useRef<HTMLDivElement>(null);
  const lineTexts = useMemo(() => transcription.lines?.map(({ text }) => text) ?? [], [transcription.lines]);
  const search = useTranscriptSearch(lineTexts);
  const searchRef = useRef<HTMLInputElement>(null);
  /** Each Ctrl+F, so that the field takes the focus after the tab changes. */
  const [findRequests, setFindRequests] = useState(0);
  const exporting = useFolderAction("save_transcript", onError);
  const summary = useSummary(id);
  const exportingSummary = useFolderAction("save_summary", onError);
  const obsidian = useObsidianNote(recording, obsidianVault, onError);
  const question = obsidian?.question;
  const playerRef = useRef<HTMLDivElement>(null);
  const [isPlayerInView, setIsPlayerInView] = useState(true);
  const hasTranscript = transcription.lines !== undefined;
  /** Each F2 and each Del. */
  const [keyRequests, setKeyRequests] = useState({ rename: 0, delete: 0 });

  useEffect(() => {
    function handleKey(event: KeyboardEvent) {
      const action = recordingKey(event);
      if (!action) return;
      event.preventDefault();
      setKeyRequests((requests) => ({ ...requests, [action]: requests[action] + 1 }));
    }
    window.addEventListener("keydown", handleKey);
    return () => window.removeEventListener("keydown", handleKey);
  }, []);

  useEffect(() => {
    const element = playerRef.current;
    if (!element || typeof IntersectionObserver === "undefined") return undefined;
    // Out of view only when scrolled past, and not when below the screen.
    const observer = new IntersectionObserver(([entry]) =>
      setIsPlayerInView(entry!.isIntersecting || entry!.boundingClientRect.top > 0),
    );
    observer.observe(element);
    return () => observer.disconnect();
  }, [state]);

  useEffect(() => {
    if (!hasTranscript) return undefined;
    function handleKey(event: KeyboardEvent) {
      const isFind = (event.ctrlKey || event.metaKey) && !event.altKey && event.key.toLowerCase() === "f";
      // A dialog on top keeps its keys.
      if (!isFind || document.querySelector('[role="dialog"], [role="alertdialog"]')) return;
      event.preventDefault();
      setTab("transcript");
      setFindRequests((count) => count + 1);
    }
    window.addEventListener("keydown", handleKey);
    return () => window.removeEventListener("keydown", handleKey);
  }, [hasTranscript]);

  // Once the tab shows the field.
  useEffect(() => {
    if (findRequests === 0) return;
    searchRef.current?.focus();
    searchRef.current?.select();
  }, [findRequests]);
  const mixedLevels = useMemo(() => {
    const tracks = Object.values(waveforms ?? {});
    return tracks[0]?.map((_, bar) => Math.max(...tracks.map((levels) => levels[bar] ?? 0)));
  }, [waveforms]);

  function showTranscript() {
    setTab("transcript");
    // After the tab shows the transcript. From the tabs, so that the bar on top does not cover it.
    requestAnimationFrame(() => {
      const isCalm = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
      tabsRef.current?.scrollIntoView({ behavior: isCalm ? "auto" : "smooth" });
      transcriptRef.current?.focus({ preventScroll: true });
    });
  }

  async function rename(next: string) {
    try {
      await invoke("rename_recording", { id, title: next });
    } catch (error) {
      onError(String(error));
    }
  }

  async function remove() {
    try {
      await invoke("delete_recordings", { ids: [id] });
      onBack();
    } catch (error) {
      onError(String(error));
    }
  }

  const formatLabel = `${recording.format.toUpperCase()} · 48 kHz, ${texts.details.bits}`;
  const facts = [
    formatDuration(recording.durationSeconds),
    formatBytes(recording.sizeBytes),
    recording.format.toUpperCase(),
  ];

  const trackList = (
    <TrackList
      tracks={recording.tracks}
      player={player}
      waveforms={waveforms}
      isLocked={isPlayerLocked}
    />
  );

  return (
    <div className="mx-auto flex max-w-content animate-screen flex-col gap-3.5 px-5.5 pt-5 pb-7">
      <section className="flex flex-wrap items-end gap-5">
        <div
          data-tone={recordingTone(id)}
          className="cover-gradient relative size-37.5 shrink-0 overflow-hidden rounded-xl border border-line-strong"
        >
          <div className="cover-dots absolute inset-0" />
          <Waveform
            levels={recording.waveform}
            className="absolute top-[30%] left-[14%] h-[40%] w-[72%] text-(--tone-highlight)"
          />
        </div>
        <div className="flex min-w-0 shrink grow basis-100 flex-col gap-2.5 pb-1">
          <span className="flex items-center gap-2 text-xs text-subtle">
            {formatFullDate(recording.recordedAt)}
            {badge && (
              <span className="rounded-sm border border-line-strong px-1.5 py-0.5 text-2xs text-soft">
                {badge}
              </span>
            )}
          </span>
          <EditableTitle
            key={title}
            title={title}
            onRename={(next) => void rename(next)}
            editRequests={keyRequests.rename}
          />
          <span className="text-sm text-muted">{facts.join(" · ")}</span>
        </div>
        <div className="flex gap-2 pb-1">
          {state !== "failed" && (
            <TranscribeButton
              status={transcription.status}
              isConverting={isConverting}
              onStart={transcription.start}
              onShow={showTranscript}
            />
          )}
          <FileInfoDialog
            rows={[
              [texts.details.location, `recordings/${id}`],
              [texts.details.format, formatLabel],
              [
                texts.details.channels,
                recording.tracks.length === 1 ? texts.details.oneTrack : texts.details.twoTracks,
              ],
              [texts.details.size, formatBytes(recording.sizeBytes)],
              [texts.details.created, formatFullDate(recording.recordedAt)],
            ]}
          />
          <RecordingMenu
            recording={recording}
            onDeleted={onBack}
            deleteRequests={keyRequests.delete}
            showsKeys
            onNotice={onError}
          />
        </div>
      </section>
      {warnings.length > 0 && (
        <ul className="flex flex-col gap-1 text-md text-warning">
          {warnings.map((warning) => (
            <li key={warning}>{warning}</li>
          ))}
        </ul>
      )}
      {state !== "failed" && (
        <div ref={playerRef}>
          <Player
            player={player}
            levels={mixedLevels ?? recording.waveform}
            durationSeconds={recording.durationSeconds}
            isLocked={isPlayerLocked}
          />
        </div>
      )}
      {!transcription.lines && state !== "failed" && trackList}
      {transcription.lines && (
        <Tabs.Root ref={tabsRef} value={tab} onValueChange={setTab} className="flex flex-col">
          {/* Takes no room, so that nothing jumps when the small player comes. */}
          <div className="sticky top-0 z-30 h-0">
            {!isPlayerInView && state !== "failed" && (
              <div className="absolute inset-x-0 top-0 bg-background pt-3">
                <MiniPlayer
                  player={player}
                  levels={mixedLevels ?? recording.waveform}
                  durationSeconds={recording.durationSeconds}
                  isLocked={isPlayerLocked}
                />
              </div>
            )}
          </div>
          <Tabs.List className="flex gap-1 border-b border-line">
            {(state === "failed" ? (["transcript", "summary"] as const) : (["transcript", "summary", "audio"] as const)).map((value) => (
              <Tabs.Trigger
                key={value}
                value={value}
                className="-mb-px border-b-2 border-transparent px-3.5 py-2 text-md text-muted transition-colors duration-120 hover:text-foreground data-[state=active]:border-primary data-[state=active]:font-medium data-[state=active]:text-foreground"
              >
                {value === "summary" ? texts.summary.tab : texts.sections[value]}
              </Tabs.Trigger>
            ))}
          </Tabs.List>
          {/* Stays on top while scrolling, under the small player once the big one is gone. */}
          <div
            className={cn(
              "sticky z-20 bg-background",
              !isPlayerInView && state !== "failed" ? "top-15.5" : "top-0",
            )}
          >
            {tab === "transcript" && (
              <TranscriptToolbar
                search={search}
                isExporting={exporting.isRunning}
                onExport={(format) => exporting.start({ id, format })}
                obsidian={obsidian}
                inputRef={searchRef}
                className="py-3"
              />
            )}
          </div>
          <Tabs.Content value="transcript" className="outline-none">
            <TranscriptView
              ref={transcriptRef}
              lines={transcription.lines}
              player={player}
              isLocked={isPlayerLocked || state === "failed"}
              hits={search.hits}
              current={search.current}
            />
          </Tabs.Content>
          <Tabs.Content value="summary" className="outline-none">
            <SummaryView
              summary={summary}
              provider={summaryProvider}
              hasSpeech={transcription.lines.length > 0}
              isExporting={exportingSummary.isRunning}
              onExport={(format) => exportingSummary.start({ id, format })}
              onOpenIntegrations={onOpenIntegrations}
            />
          </Tabs.Content>
          <Tabs.Content value="audio" className="pt-3.5 outline-none">
            {state !== "failed" && trackList}
          </Tabs.Content>
        </Tabs.Root>
      )}
      <ConfirmDialog
        isOpen={state === "failed" && !isKept}
        onOpenChange={(isOpen) => setIsKept(!isOpen)}
        title={texts.corrupted.title}
        description={texts.corrupted.description}
        cancelLabel={texts.corrupted.keep}
        confirmLabel={t.common.delete}
        onConfirm={() => void remove()}
      />
      <ConfirmDialog
        isOpen={question?.kind === "replace"}
        onOpenChange={() => obsidian?.onDismiss()}
        title={texts.obsidian.replace.title}
        description={
          question?.kind === "replace" && question.renames
            ? `${texts.obsidian.replace.description} ${texts.obsidian.replace.renames}`
            : texts.obsidian.replace.description
        }
        cancelLabel={t.common.cancel}
        confirmLabel={texts.obsidian.replace.confirm}
        onConfirm={() => obsidian?.onConfirm()}
      />
      <ConfirmDialog
        isOpen={question?.kind === "missing"}
        onOpenChange={() => obsidian?.onDismiss()}
        title={texts.obsidian.missing.title}
        description={texts.obsidian.missing.description}
        cancelLabel={t.common.cancel}
        confirmLabel={texts.obsidian.missing.confirm}
        confirmVariant="primary"
        onConfirm={() => obsidian?.onConfirm()}
      />
    </div>
  );
}
