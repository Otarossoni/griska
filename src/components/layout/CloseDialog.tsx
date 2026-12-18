import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";
import { ConfirmDialog } from "@/components/ui/ConfirmDialog";
import { useI18n } from "@/i18n/i18n";
import { useTauriEvent } from "@/lib/use-tauri-event";

/** Rust asks for this confirmation before quitting while recording. */
export function CloseDialog() {
  const [isOpen, setIsOpen] = useState(false);
  const texts = useI18n().t.window.closeWhileRecording;
  useTauriEvent("close-requested", () => setIsOpen(true));

  return (
    <ConfirmDialog
      isOpen={isOpen}
      onOpenChange={setIsOpen}
      title={texts.title}
      description={texts.description}
      cancelLabel={texts.cancel}
      confirmLabel={texts.confirm}
      onConfirm={() => void invoke("stop_and_quit")}
    />
  );
}
