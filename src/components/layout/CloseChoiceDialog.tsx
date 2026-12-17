import * as AlertDialog from "@radix-ui/react-alert-dialog";
import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";
import { Button } from "@/components/ui/Button";
import { useTauriEvent } from "@/lib/use-tauri-event";

/** Rust asks this when the window is closed and the settings say to ask. */
export function CloseChoiceDialog() {
  const [isOpen, setIsOpen] = useState(false);
  useTauriEvent("close-choice-requested", () => setIsOpen(true));

  return (
    <AlertDialog.Root open={isOpen} onOpenChange={setIsOpen}>
      <AlertDialog.Portal>
        <AlertDialog.Overlay className="fixed inset-0 z-40 bg-overlay" />
        <AlertDialog.Content className="fixed top-1/2 left-1/2 z-50 flex w-110 -translate-1/2 flex-col gap-2 rounded-xl border border-line-strong bg-menu p-5 shadow-menu">
          <AlertDialog.Title className="text-xl font-semibold">Fechar a janela</AlertDialog.Title>
          <AlertDialog.Description className="text-md leading-[1.55] text-muted">
            Na bandeja, o Griska continua pronto para gravar. Para não ver esta pergunta, escolha
            o que fazer em Configurações › Geral.
          </AlertDialog.Description>
          <div className="mt-3 flex justify-end gap-2">
            <AlertDialog.Cancel asChild>
              <Button>Cancelar</Button>
            </AlertDialog.Cancel>
            <AlertDialog.Action asChild onClick={() => void invoke("quit_app")}>
              <Button>Encerrar</Button>
            </AlertDialog.Action>
            <AlertDialog.Action asChild onClick={() => void invoke("hide_window")}>
              <Button variant="primary">Minimizar para a bandeja</Button>
            </AlertDialog.Action>
          </div>
        </AlertDialog.Content>
      </AlertDialog.Portal>
    </AlertDialog.Root>
  );
}
