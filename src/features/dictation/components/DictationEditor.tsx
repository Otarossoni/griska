import { Check, Copy, Eraser, LoaderCircle } from "lucide-react";
import { useLayoutEffect, type ReactNode, type RefObject } from "react";
import { Button } from "@/components/ui/Button";
import { useI18n } from "@/i18n/i18n";
import { countWords } from "@/lib/count-words";
import type { Dictation } from "@/lib/use-dictation";

/** Distance from the end, in pixels, that still counts as following the text. */
const END_TOLERANCE = 8;

/**
 * Shows `text` without disturbing who is editing: what is new at the end goes in without moving
 * the cursor, the selection or the scroll, unless they were at the end.
 */
function showText(area: HTMLTextAreaElement, text: string) {
  const { value, selectionStart, scrollTop, scrollHeight, clientHeight } = area;
  if (value === text) return;
  if (!text.startsWith(value)) {
    area.value = text;
    return;
  }
  const isCursorAtEnd = selectionStart === value.length;
  const isScrolledToEnd = scrollHeight - scrollTop - clientHeight <= END_TOLERANCE;
  area.setRangeText(text.slice(value.length), value.length, value.length, "preserve");
  if (isCursorAtEnd) area.setSelectionRange(text.length, text.length);
  area.scrollTop = isCursorAtEnd && isScrolledToEnd ? area.scrollHeight : scrollTop;
}

type DictationEditorProps = {
  dictation: Dictation;
  area: RefObject<HTMLTextAreaElement | null>;
  /** Shown before the other buttons. */
  historyButton: ReactNode;
};

export function DictationEditor({ dictation, area, historyButton }: DictationEditorProps) {
  const { state, text, isCopied, setText, clear, copy } = dictation;
  const isEmpty = text.trim() === "";
  const { t } = useI18n();
  const texts = t.dictation;
  const isActive = state.status !== "idle";
  const isWriting = state.status === "listening" || state.status === "finishing";

  // React would replace the whole value, which moves the cursor to the end.
  useLayoutEffect(() => {
    if (area.current) showText(area.current, text);
  }, [text]);

  return (
    <div className="flex flex-1 flex-col rounded-xl border border-line-strong bg-surface-translucent focus-within:border-line-control-hover">
      <textarea
        ref={area}
        aria-label={texts.text}
        onChange={(event) => setText(event.target.value)}
        placeholder={texts.placeholder}
        className="scroll-area min-h-60 flex-1 resize-none bg-transparent px-5 py-4.5 text-xl leading-[1.7] outline-none placeholder:text-faint"
      />
      <div className="flex items-center gap-2 border-t border-line-subtle px-3 py-2.5">
        <span role="status" className="flex flex-1 items-center gap-2 px-2 text-xs text-muted">
          {isWriting && (
            <LoaderCircle size={13} strokeWidth={2.2} aria-hidden="true" className="animate-spin" />
          )}
          {isWriting
            ? texts.transcribing
            : isCopied
              ? texts.copied
              : isEmpty
                ? texts.noText
                : countWords(text)}
        </span>
        {historyButton}
        <Button size="sm" disabled={text === "" || isActive} onClick={clear}>
          <Eraser size={14} aria-hidden="true" />
          {t.common.clear}
        </Button>
        <Button variant="primary" size="sm" disabled={isEmpty} onClick={copy}>
          {isCopied ? (
            <Check size={14} aria-hidden="true" />
          ) : (
            <Copy size={14} aria-hidden="true" />
          )}
          {t.common.copy}
        </Button>
      </div>
    </div>
  );
}
