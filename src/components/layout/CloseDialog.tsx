import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";
import { ConfirmDialog } from "@/components/ui/ConfirmDialog";
import { useTauriEvent } from "@/lib/use-tauri-event";

/** Rust holds the window open while recording and asks for this confirmation. */
export function CloseDialog() {
  const [isOpen, setIsOpen] = useState(false);
  useTauriEvent("close-requested", () => setIsOpen(true));

  return (
    <ConfirmDialog
      isOpen={isOpen}
      onOpenChange={setIsOpen}
      title="Parar a gravação e fechar?"
      description="A gravação será salva antes de o Griska fechar."
      cancelLabel="Continuar gravando"
      confirmLabel="Parar e fechar"
      onConfirm={() => void invoke("stop_and_quit")}
    />
  );
}
