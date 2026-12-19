import { Check, Copy, Pencil, Pin, Trash2 } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { Button } from "@/components/ui/Button";
import { ConfirmDialog } from "@/components/ui/ConfirmDialog";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import { countWords } from "@/lib/count-words";
import { formatRecordedAt } from "@/lib/format-recorded-at";
import type { Dictation } from "@/lib/use-dictation";
import type { DictatedText } from "@/lib/use-dictation-history";

/** How long "Copied" stays on an entry. */
const COPIED_MS = 1_600;

type ActionProps = {
  label: string;
  disabled?: boolean;
  onClick: () => void;
  className?: string;
  children: ReactNode;
};

function Action({ label, className = "text-muted", ...props }: ActionProps) {
  return (
    <button
      type="button"
      aria-label={label}
      title={label}
      className={cn(
        "grid size-7 place-items-center rounded-sm -outline-offset-2 transition-colors duration-120 enabled:hover:bg-surface-active enabled:hover:text-foreground disabled:opacity-40",
        className,
      )}
      {...props}
    />
  );
}

type EntryProps = {
  entry: DictatedText;
  isOpen: boolean;
  isDictating: boolean;
  onCopy: () => Promise<boolean>;
  onEdit: () => void;
  onPin: () => void;
  onDelete: () => void;
};

/** A text of the history. Its actions show up under the mouse or with the keyboard. */
function Entry({ entry, isOpen, isDictating, onCopy, onEdit, onPin, onDelete }: EntryProps) {
  const { text, isPinned, updatedAt } = entry;
  /** When it was last copied, while that is shown. */
  const [copiedAt, setCopiedAt] = useState<number>();
  const isCopied = copiedAt !== undefined;
  const { t } = useI18n();
  const texts = t.dictation.history;

  useEffect(() => {
    if (copiedAt === undefined) return;
    const timeout = setTimeout(() => setCopiedAt(undefined), COPIED_MS);
    return () => clearTimeout(timeout);
  }, [copiedAt]);

  async function copy() {
    if (await onCopy()) setCopiedAt(Date.now());
  }

  return (
    <li
      className={cn(
        "group relative rounded-lg border transition-colors duration-120",
        isOpen ? "bg-surface-active" : "bg-surface",
        isCopied
          ? "border-primary/50"
          : isOpen
            ? "border-line-control"
            : "border-line hover:border-line-control",
      )}
    >
      <button
        type="button"
        title={t.common.copy}
        aria-current={isOpen}
        onClick={() => void copy()}
        className="flex w-full flex-col gap-1.5 rounded-lg px-2.5 pt-2.5 pb-2 text-left -outline-offset-2"
      >
        <span className="line-clamp-3 w-full text-sm leading-normal break-words text-soft">
          {text}
        </span>
        <span className="flex w-full items-center gap-1.5 text-2xs text-subtle">
          {isPinned && (
            <Pin size={11} fill="currentColor" aria-label={texts.pinned} className="text-primary" />
          )}
          {formatRecordedAt(updatedAt)} · {countWords(text)}
          {isCopied && (
            <span role="status" className="ml-auto flex items-center gap-1 text-primary">
              <Check size={12} strokeWidth={2.2} aria-hidden="true" />
              {texts.copied}
            </span>
          )}
        </span>
      </button>
      <div
        className={cn(
          "absolute top-1.5 right-1.5 flex gap-0.5 rounded-lg border border-line-strong bg-menu p-0.5 transition duration-150",
          "group-hover:translate-x-0 group-hover:opacity-100 group-has-focus-visible:translate-x-0 group-has-focus-visible:opacity-100",
          !isCopied && "translate-x-2 opacity-0",
        )}
      >
        <Action label={t.common.copy} onClick={() => void copy()}>
          <Copy size={14} aria-hidden="true" />
        </Action>
        <Action
          label={isDictating ? texts.finishToEdit : texts.edit}
          disabled={isDictating}
          onClick={onEdit}
        >
          <Pencil size={14} aria-hidden="true" />
        </Action>
        <Action
          label={isPinned ? texts.unpin : texts.pin}
          onClick={onPin}
          className={isPinned ? "text-primary" : undefined}
        >
          <Pin size={14} fill={isPinned ? "currentColor" : "none"} aria-hidden="true" />
        </Action>
        {/* The next phrase would bring back the text being dictated. */}
        <Action label={t.common.delete} disabled={isDictating && isOpen} onClick={onDelete}>
          <Trash2 size={14} aria-hidden="true" />
        </Action>
      </div>
    </li>
  );
}

type DictationHistoryProps = {
  dictation: Dictation;
  /** Called after a text goes to the screen to be edited. */
  onEdit: () => void;
};

/** The pinned texts and the last dictated ones. Fills the height of its container. */
export function DictationHistory({ dictation, onEdit }: DictationHistoryProps) {
  const { entries, openId, copy, open, setPinned, remove, clear } = dictation.history;
  const [isClearing, setIsClearing] = useState(false);
  const { t } = useI18n();
  const texts = t.dictation.history;
  const isDictating = dictation.state.status !== "idle";
  const pinned = entries.filter((entry) => entry.isPinned);
  const recent = entries.filter((entry) => !entry.isPinned);

  return (
    <>
      <h2 className="shrink-0 border-b border-line-subtle px-3.5 py-3 text-lg font-semibold">
        {texts.title}
      </h2>
      <div className="scroll-area min-h-0 flex-1 p-2">
        <ul className="flex flex-col gap-1.5">
          {[...pinned, ...recent].map((entry) => (
            <Entry
              key={entry.id}
              entry={entry}
              isOpen={entry.id === openId}
              isDictating={isDictating}
              onCopy={() => copy(entry)}
              onEdit={() => {
                open(entry);
                onEdit();
              }}
              onPin={() => setPinned(entry.id, !entry.isPinned)}
              onDelete={() => remove(entry.id)}
            />
          ))}
        </ul>
        {entries.length === 0 && (
          <p className="px-3 py-6 text-center text-sm leading-normal text-subtle">
            {texts.empty}
          </p>
        )}
      </div>
      {recent.length > 0 && (
        <div className="flex shrink-0 justify-end border-t border-line-subtle px-2.5 py-2">
          <Button
            variant="ghost"
            size="xs"
            disabled={isDictating}
            onClick={() => setIsClearing(true)}
          >
            {texts.clear}
          </Button>
        </div>
      )}
      <ConfirmDialog
        isOpen={isClearing}
        onOpenChange={setIsClearing}
        title={texts.confirmTitle}
        description={texts.confirmDescription}
        cancelLabel={t.common.cancel}
        confirmLabel={t.common.clear}
        onConfirm={clear}
      />
    </>
  );
}
