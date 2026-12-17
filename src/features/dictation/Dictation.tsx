import type { AudioSource } from "@/lib/use-audio-sources";
import type { Dictation as DictationControls } from "@/lib/use-dictation";
import { DictationEditor } from "./components/DictationEditor";
import { DictationPanel } from "./components/DictationPanel";

type DictationProps = {
  dictation: DictationControls;
  microphone: AudioSource;
  isRecording: boolean;
};

export function Dictation({ dictation, microphone, isRecording }: DictationProps) {
  return (
    <div className="mx-auto flex min-h-full max-w-content flex-col gap-3 px-5.5 pt-5 pb-7">
      <DictationPanel dictation={dictation} microphone={microphone} isRecording={isRecording} />
      <DictationEditor dictation={dictation} />
    </div>
  );
}
