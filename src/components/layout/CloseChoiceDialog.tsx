import * as AlertDialog from "@radix-ui/react-alert-dialog";
import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";
import { Button } from "@/components/ui/Button";
import { useI18n } from "@/i18n/i18n";
import { useTauriEvent } from "@/lib/use-tauri-event";

/** Rust asks this when the window is closed and the settings say to ask. */
export function CloseChoiceDialog() {
  const [isOpen, setIsOpen] = useState(false);
  const { t } = useI18n();
  const texts = t.window.closeChoice;
  useTauriEvent("close-choice-requested", () => setIsOpen(true));

  return (
    <AlertDialog.Root open={isOpen} onOpenChange={setIsOpen}>
      <AlertDialog.Portal>
        <AlertDialog.Overlay className="fixed inset-0 z-40 bg-overlay" />
        <AlertDialog.Content className="fixed top-1/2 left-1/2 z-50 flex w-110 -translate-1/2 flex-col gap-2 rounded-xl border border-line-strong bg-menu p-5 shadow-menu">
          <AlertDialog.Title className="text-xl font-semibold">{texts.title}</AlertDialog.Title>
          <AlertDialog.Description className="text-md leading-[1.55] text-muted">
            {texts.description}
          </AlertDialog.Description>
          <div className="mt-3 flex justify-end gap-2">
            <AlertDialog.Cancel asChild>
              <Button>{t.common.cancel}</Button>
            </AlertDialog.Cancel>
            <AlertDialog.Action asChild onClick={() => void invoke("quit_app")}>
              <Button>{texts.quit}</Button>
            </AlertDialog.Action>
            <AlertDialog.Action asChild onClick={() => void invoke("hide_window")}>
              <Button variant="primary">{texts.toTray}</Button>
            </AlertDialog.Action>
          </div>
        </AlertDialog.Content>
      </AlertDialog.Portal>
    </AlertDialog.Root>
  );
}
