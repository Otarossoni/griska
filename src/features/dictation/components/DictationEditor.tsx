import { Check, Copy, Eraser, LoaderCircle } from "lucide-react";
import { useLayoutEffect, useRef, useState } from "react";
import { Button } from "@/components/ui/Button";
import { ConfirmDialog } from "@/components/ui/ConfirmDialog";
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

function countWords(text: string): string {
  const count = text.split(/\s+/).filter(Boolean).length;
  if (count === 0) return "Nenhum texto ainda";
  return count === 1 ? "1 palavra" : `${count} palavras`;
}

export function DictationEditor({ dictation }: { dictation: Dictation }) {
  const { state, text, isCopied, setText, copy } = dictation;
  const area = useRef<HTMLTextAreaElement>(null);
  const [isClearing, setIsClearing] = useState(false);
  const isEmpty = text.trim() === "";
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
        aria-label="Texto do ditado"
        onChange={(event) => setText(event.target.value)}
        placeholder="Clique em “Iniciar ditado” e comece a falar. O texto aparece aqui a cada pausa e pode ser corrigido a qualquer momento."
        className="scroll-area min-h-60 flex-1 resize-none bg-transparent px-5 py-4.5 text-xl leading-[1.7] outline-none placeholder:text-faint"
      />
      <div className="flex items-center gap-2 border-t border-line-subtle px-3 py-2.5">
        <span role="status" className="flex flex-1 items-center gap-2 px-2 text-xs text-muted">
          {isWriting && (
            <LoaderCircle size={13} strokeWidth={2.2} aria-hidden="true" className="animate-spin" />
          )}
          {isWriting ? "Transcrevendo" : isCopied ? "Texto copiado" : countWords(text)}
        </span>
        <Button size="sm" disabled={isEmpty} onClick={copy}>
          {isCopied ? (
            <Check size={14} aria-hidden="true" className="text-primary" />
          ) : (
            <Copy size={14} aria-hidden="true" />
          )}
          Copiar
        </Button>
        <Button size="sm" disabled={text === "" || isActive} onClick={() => setIsClearing(true)}>
          <Eraser size={14} aria-hidden="true" />
          Limpar
        </Button>
      </div>
      <ConfirmDialog
        isOpen={isClearing}
        onOpenChange={setIsClearing}
        title="Limpar o texto?"
        description="O texto será apagado."
        cancelLabel="Cancelar"
        confirmLabel="Limpar"
        onConfirm={() => setText("")}
      />
    </div>
  );
}
