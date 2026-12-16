import { Search, X } from "lucide-react";
import { Button } from "@/components/ui/Button";
import type { Recorder } from "@/lib/use-recorder";

type TopBarProps = {
  title: string;
  recorder: Recorder;
  query: string;
  onQueryChange: (query: string) => void;
};

export function TopBar({ title, recorder, query, onQueryChange }: TopBarProps) {
  return (
    <header className="flex h-16 shrink-0 items-center gap-3 border-b border-line-subtle px-5.5">
      <span className="min-w-0 flex-1 truncate text-xl font-semibold">{title}</span>

      <Button onClick={recorder.start} disabled={!recorder.canStart}>
        <span className="size-2 rounded-full bg-record" />
        Nova gravação
      </Button>

      <label className="flex h-9 w-70 items-center gap-2 rounded-lg border border-line bg-surface px-3 text-faint focus-within:border-primary">
        <span className="sr-only">Buscar gravações</span>
        <input
          value={query}
          onChange={(event) => onQueryChange(event.target.value)}
          placeholder="Buscar gravações"
          className="min-w-0 flex-1 bg-transparent text-md text-foreground outline-none placeholder:text-faint"
        />
        {query ? (
          <button
            type="button"
            aria-label="Limpar busca"
            onClick={() => onQueryChange("")}
            className="text-muted hover:text-foreground"
          >
            <X size={13} strokeWidth={2} aria-hidden="true" />
          </button>
        ) : (
          <Search size={14} strokeWidth={1.75} aria-hidden="true" />
        )}
      </label>
    </header>
  );
}
