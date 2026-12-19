import { invoke } from "@tauri-apps/api/core";
import { Trash2 } from "lucide-react";
import { useMemo, useRef, useState } from "react";
import { Button } from "@/components/ui/Button";
import { ConfirmDialog } from "@/components/ui/ConfirmDialog";
import { EditableTitle } from "@/components/ui/EditableTitle";
import { FolderWarningDialog } from "@/components/ui/FolderWarningDialog";
import { Waveform } from "@/components/ui/Waveform";
import { useI18n } from "@/i18n/i18n";
import { formatBytes } from "@/lib/format-bytes";
import { formatDuration } from "@/lib/format-duration";
import { formatFullDate } from "@/lib/format-recorded-at";
import { recordingBadge, recordingTone, type Recording } from "@/lib/recording";
import { usePlayer } from "@/lib/use-player";
import { useTranscription } from "@/lib/use-transcription";
import { useWaveforms } from "@/lib/use-waveforms";
import { FileInfoDialog } from "./components/FileInfoDialog";
import { Player } from "./components/Player";
import { TrackList } from "./components/TrackList";
import { TranscribeButton } from "./components/TranscribeButton";
import { TranscriptView } from "./components/TranscriptView";

type RecordingDetailProps = {
  recording: Recording;
  /** Whether it cannot be played, because the microphone is in use. */
  isPlayerLocked: boolean;
  onBack: () => void;
  onError: (message: string) => void;
};

export function RecordingDetail({
  recording,
  isPlayerLocked,
  onBack,
  onError,
}: RecordingDetailProps) {
  const [isConfirming, setIsConfirming] = useState(false);
  const [isFolderWarning, setIsFolderWarning] = useState(false);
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
  const mixedLevels = useMemo(() => {
    const tracks = Object.values(waveforms ?? {});
    return tracks[0]?.map((_, bar) => Math.max(...tracks.map((levels) => levels[bar] ?? 0)));
  }, [waveforms]);

  function showTranscript() {
    const isCalm = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    transcriptRef.current?.scrollIntoView({ behavior: isCalm ? "auto" : "smooth" });
    transcriptRef.current?.focus({ preventScroll: true });
  }

  async function openFolder() {
    try {
      await invoke("open_recording_folder", { id });
    } catch (error) {
      onError(String(error));
    }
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
          <EditableTitle key={title} title={title} onRename={(next) => void rename(next)} />
          <span className="text-sm text-muted">{facts.join(" · ")}</span>
        </div>
        <div className="flex gap-2 pb-1">
          <Button onClick={() => setIsFolderWarning(true)}>{texts.openFolder}</Button>
          {state !== "failed" && (
            <TranscribeButton
              status={transcription.status}
              isConverting={isConverting}
              onStart={transcription.start}
              onShow={showTranscript}
            />
          )}
          <Button
            size="icon"
            aria-label={texts.delete}
            title={isConverting ? t.common.waitForConversion : texts.delete}
            onClick={() => setIsConfirming(true)}
            disabled={isConverting}
            className="text-record-soft"
          >
            <Trash2 size={15} strokeWidth={1.75} aria-hidden="true" />
          </Button>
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
        <Player
          player={player}
          levels={mixedLevels ?? recording.waveform}
          durationSeconds={recording.durationSeconds}
          isLocked={isPlayerLocked}
        />
      )}
      {state !== "failed" && (
        <TrackList
          tracks={recording.tracks}
          player={player}
          waveforms={waveforms}
          isLocked={isPlayerLocked}
        />
      )}
      {transcription.lines && (
        <TranscriptView
          ref={transcriptRef}
          lines={transcription.lines}
          player={player}
          isLocked={isPlayerLocked || state === "failed"}
        />
      )}
      <FolderWarningDialog
        isOpen={isFolderWarning}
        onOpenChange={setIsFolderWarning}
        onConfirm={() => void openFolder()}
      />
      <ConfirmDialog
        isOpen={isConfirming}
        onOpenChange={setIsConfirming}
        title={texts.confirmDelete.title}
        description={texts.confirmDelete.description}
        cancelLabel={t.common.cancel}
        confirmLabel={t.common.delete}
        onConfirm={() => void remove()}
      />
      <ConfirmDialog
        isOpen={state === "failed" && !isKept}
        onOpenChange={(isOpen) => setIsKept(!isOpen)}
        title={texts.corrupted.title}
        description={texts.corrupted.description}
        cancelLabel={texts.corrupted.keep}
        confirmLabel={t.common.delete}
        onConfirm={() => void remove()}
      />
    </div>
  );
}
