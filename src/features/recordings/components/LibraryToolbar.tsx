import { ChevronDown, LayoutGrid, List } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import { librarySorts, type Library, type LibrarySort } from "../use-library";
import { FilterMenu } from "./FilterMenu";

const views = [
  { view: "grid", icon: LayoutGrid },
  { view: "list", icon: List },
] as const;

export function LibraryToolbar({ library }: { library: Library }) {
  const texts = useI18n().t.recordings;
  return (
    <div className="flex flex-wrap items-center gap-2">
      <FilterMenu library={library} />

      <label className="relative ml-auto flex items-center gap-2 text-sm text-muted">
        {texts.sortBy}
        <select
          value={library.sort}
          onChange={(event) => library.setSort(event.target.value as LibrarySort)}
          className="h-8 appearance-none rounded-md border border-line-control pr-7.5 pl-2.5 text-foreground"
        >
          {librarySorts.map((sort) => (
            <option key={sort} value={sort} className="bg-menu text-foreground">
              {texts.sorts[sort]}
            </option>
          ))}
        </select>
        <ChevronDown
          size={13}
          aria-hidden="true"
          className="pointer-events-none absolute right-2.25"
        />
      </label>

      <div
        role="group"
        aria-label={texts.view}
        className="flex overflow-hidden rounded-md border border-line-control"
      >
        {views.map(({ view, icon: Icon }) => (
          <button
            key={view}
            type="button"
            aria-label={texts.views[view]}
            title={texts.views[view]}
            aria-pressed={library.view === view}
            onClick={() => library.setView(view)}
            className={cn(
              "grid h-7.5 w-8 place-items-center -outline-offset-2",
              library.view === view
                ? "bg-surface-active text-foreground"
                : "text-faint hover:text-foreground",
            )}
          >
            <Icon size={14} strokeWidth={1.75} aria-hidden="true" />
          </button>
        ))}
      </div>
    </div>
  );
}
