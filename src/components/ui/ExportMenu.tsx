import * as DropdownMenu from "@radix-ui/react-dropdown-menu";
import { ChevronDown, FileDown } from "lucide-react";
import type { ReactNode } from "react";
import { useI18n } from "@/i18n/i18n";
import { Button } from "./Button";

/** Mirrors `TranscriptFormat` in src-tauri/src/export.rs. */
export type TextFormat = "markdown" | "text";

export const exportItemClass =
  "flex h-8.5 items-center rounded-md px-2.5 text-md text-soft outline-none data-disabled:opacity-40 data-highlighted:bg-surface-hover data-highlighted:text-foreground";

type ExportMenuProps = {
  isExporting: boolean;
  onExport: (format: TextFormat) => void;
  /** More items, after the formats. */
  children?: ReactNode;
};

/** Saves a text of a recording as Markdown or plain text. */
export function ExportMenu({ isExporting, onExport, children }: ExportMenuProps) {
  const texts = useI18n().t.recording.transcript.export;

  return (
    <DropdownMenu.Root modal={false}>
      <DropdownMenu.Trigger asChild>
        <Button size="sm" aria-label={texts.label} disabled={isExporting}>
          <FileDown size={14} strokeWidth={1.75} aria-hidden="true" />
          {texts.label}
          <ChevronDown size={14} strokeWidth={1.75} aria-hidden="true" />
        </Button>
      </DropdownMenu.Trigger>
      <DropdownMenu.Portal>
        <DropdownMenu.Content
          align="end"
          sideOffset={6}
          collisionPadding={12}
          className="z-40 flex min-w-44 flex-col rounded-xl border border-line-strong bg-menu p-1.25 shadow-menu"
        >
          {(["markdown", "text"] as const).map((format) => (
            <DropdownMenu.Item
              key={format}
              onSelect={() => onExport(format)}
              className={exportItemClass}
            >
              {texts[format]}
            </DropdownMenu.Item>
          ))}
          {children}
        </DropdownMenu.Content>
      </DropdownMenu.Portal>
    </DropdownMenu.Root>
  );
}
