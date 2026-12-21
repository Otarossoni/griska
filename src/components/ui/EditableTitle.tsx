import { Pencil } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import { isNewRequest } from "@/lib/key-target";

type EditableTitleProps = {
  title: string;
  onRename: (title: string) => void;
  /** Each time it grows, the field opens, as if the name had been clicked. */
  editRequests?: number;
  /** Size and weight of the text. */
  className?: string;
};

/** Enter or leaving the field saves; Esc cancels. An empty name changes nothing. */
export function EditableTitle({
  title,
  onRename,
  editRequests = 0,
  className = "text-title font-bold tracking-tight",
}: EditableTitleProps) {
  const [draft, setDraft] = useState<string>();
  const handledEdits = useRef(editRequests);
  useEffect(() => {
    if (isNewRequest(handledEdits, editRequests)) setDraft(title);
  }, [editRequests, title]);
  const texts = useI18n().t.recording;

  if (draft === undefined) {
    return (
      <h2 className={cn("min-w-0", className)}>
        <button
          type="button"
          title={texts.rename}
          aria-label={texts.renameTitle(title)}
          onClick={() => setDraft(title)}
          className="group -ml-2 flex max-w-full items-center gap-2.5 rounded-md px-2 text-left transition-colors duration-120 hover:bg-surface-hover"
        >
          <span className="min-w-0 truncate">{title}</span>
          <Pencil
            size={15}
            aria-hidden="true"
            className="shrink-0 text-faint group-hover:text-foreground"
          />
        </button>
      </h2>
    );
  }

  function save() {
    const next = draft?.trim();
    if (next && next !== title) onRename(next);
    setDraft(undefined);
  }

  return (
    <input
      autoFocus
      aria-label={texts.name}
      maxLength={120}
      value={draft}
      onFocus={(event) => event.target.select()}
      onChange={(event) => setDraft(event.target.value)}
      onBlur={save}
      onKeyDown={(event) => {
        if (event.key === "Enter") save();
        if (event.key === "Escape") setDraft(undefined);
      }}
      className={cn(
        "-ml-2 w-[calc(100%+1rem)] rounded-md bg-surface px-2 ring-1 ring-primary outline-none ring-inset",
        className,
      )}
    />
  );
}
