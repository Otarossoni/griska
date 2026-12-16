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
      <h2 className="min-w-0 text-title font-bold tracking-tight">
        <button
          type="button"
          title="Renomear"
          aria-label={`Renomear ${title}`}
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
      className="-ml-2 w-[calc(100%+1rem)] rounded-md bg-surface px-2 text-title font-bold tracking-tight ring-1 ring-primary outline-none ring-inset"
    />
  );
}
