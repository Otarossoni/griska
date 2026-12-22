import * as DropdownMenu from "@radix-ui/react-dropdown-menu";
import { ExternalLink, NotebookPen } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import type { ObsidianNote } from "@/lib/use-obsidian-note";
import { Button } from "./Button";
import { exportItemClass } from "./ExportMenu";

type NoteProps = { note: ObsidianNote };

/** Sends a note to Obsidian, or opens the one that is there. */
export function ObsidianButton({ note: { isSent, isBusy, onSend, onOpen } }: NoteProps) {
  const texts = useI18n().t.recording.obsidian;
  const Icon = isSent ? ExternalLink : NotebookPen;

  return (
    <Button size="sm" disabled={isBusy} onClick={isSent ? onOpen : onSend}>
      <Icon size={14} strokeWidth={1.75} aria-hidden="true" />
      {isSent ? texts.open : texts.send}
    </Button>
  );
}

/** For the end of an `ExportMenu`. Nothing before the first time. */
export function SendAgainItem({ note: { isSent, isBusy, onSend } }: NoteProps) {
  const texts = useI18n().t.recording.obsidian;
  if (!isSent) return null;

  return (
    <>
      <DropdownMenu.Separator className="mx-1 my-1.25 h-px bg-line" />
      <DropdownMenu.Item disabled={isBusy} onSelect={onSend} className={exportItemClass}>
        {texts.sendAgain}
      </DropdownMenu.Item>
    </>
  );
}
