import * as Dialog from "@radix-ui/react-dialog";
import { History } from "lucide-react";
import { useRef, useState } from "react";
import { Button } from "@/components/ui/Button";
import { useI18n } from "@/i18n/i18n";
import type { AudioSource } from "@/lib/use-audio-sources";
import type { Dictation as DictationControls } from "@/lib/use-dictation";
import { DictationEditor } from "./components/DictationEditor";
import { DictationHistory } from "./components/DictationHistory";
import { DictationPanel } from "./components/DictationPanel";

type DictationProps = {
  dictation: DictationControls;
  microphone: AudioSource;
  isRecording: boolean;
};

type HistoryDrawerProps = {
  dictation: DictationControls;
  onEdit: () => void;
};

/** Opens the history over the screen, where there is no room for it on the side. */
function HistoryDrawer({ dictation, onEdit }: HistoryDrawerProps) {
  const [isOpen, setIsOpen] = useState(false);
  const isEditing = useRef(false);
  const texts = useI18n().t.dictation.history;

  return (
    <Dialog.Root open={isOpen} onOpenChange={setIsOpen}>
      <Dialog.Trigger asChild>
        <Button size="sm" className="@min-[960px]:hidden">
          <History size={14} aria-hidden="true" />
          {texts.title}
        </Button>
      </Dialog.Trigger>
      <Dialog.Portal>
        <Dialog.Overlay className="fixed inset-0 z-30 bg-overlay" />
        <Dialog.Content
          aria-describedby={undefined}
          onCloseAutoFocus={(event) => {
            if (!isEditing.current) return;
            // Instead of going back to the button that opened it.
            event.preventDefault();
            isEditing.current = false;
            onEdit();
          }}
          className="fixed inset-y-3 right-3 z-30 flex w-80 flex-col rounded-xl border border-line-strong bg-menu shadow-menu"
        >
          <Dialog.Title className="sr-only">{texts.label}</Dialog.Title>
          <DictationHistory
            dictation={dictation}
            onEdit={() => {
              isEditing.current = true;
              setIsOpen(false);
            }}
          />
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}

export function Dictation({ dictation, microphone, isRecording }: DictationProps) {
  const area = useRef<HTMLTextAreaElement>(null);
  const { t } = useI18n();

  function focusText() {
    const { current } = area;
    current?.focus();
    current?.setSelectionRange(current.value.length, current.value.length);
  }

  return (
    <div className="@container h-full">
      <div className="mx-auto flex h-full min-h-110 max-w-content gap-3 px-5.5 pt-5 pb-7">
        {/* The columns come in, not the screen: as tall as the window, it would flash a scrollbar. */}
        <div className="flex min-w-0 flex-1 animate-screen flex-col gap-3">
          <DictationPanel dictation={dictation} microphone={microphone} isRecording={isRecording} />
          <DictationEditor
            dictation={dictation}
            area={area}
            historyButton={<HistoryDrawer dictation={dictation} onEdit={focusText} />}
          />
        </div>
        <aside
          aria-label={t.dictation.history.label}
          className="hidden w-72 shrink-0 animate-screen flex-col rounded-xl border border-line-strong bg-surface-translucent @min-[960px]:flex"
        >
          <DictationHistory dictation={dictation} onEdit={focusText} />
        </aside>
      </div>
    </div>
  );
}
