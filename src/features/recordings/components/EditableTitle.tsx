import { Pencil } from "lucide-react";
import { useState } from "react";

type EditableTitleProps = {
  title: string;
  onRename: (title: string) => void;
};

/** Enter or leaving the field saves; Esc cancels. An empty name changes nothing. */
export function EditableTitle({ title, onRename }: EditableTitleProps) {
  const [draft, setDraft] = useState<string>();

  if (draft === undefined) {
    return (
      <h2 className="min-w-0 flex-1 text-3xl font-bold tracking-[-0.02em]">
        <button
          type="button"
          title="Renomear"
          aria-label={`Renomear ${title}`}
          onClick={() => setDraft(title)}
          className="group flex max-w-full items-center gap-2.5 text-left"
        >
          <span className="truncate">{title}</span>
          <Pencil
            size={14}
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
      aria-label="Nome da gravação"
      maxLength={120}
      value={draft}
      onFocus={(event) => event.target.select()}
      onChange={(event) => setDraft(event.target.value)}
      onBlur={save}
      onKeyDown={(event) => {
        if (event.key === "Enter") save();
        if (event.key === "Escape") setDraft(undefined);
      }}
      className="min-w-0 flex-1 rounded-sm border-b border-primary bg-transparent text-3xl font-bold tracking-[-0.02em] outline-none"
    />
  );
}
