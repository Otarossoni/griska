import { ChevronDown, LayoutGrid, List } from "lucide-react";
import { cn } from "@/lib/cn";
import {
  filterLabels,
  sortLabels,
  type Library,
  type LibraryFilter,
  type LibrarySort,
} from "../use-library";

const views = [
  { view: "grid", label: "Grade", icon: LayoutGrid },
  { view: "list", label: "Lista", icon: List },
] as const;

export function LibraryToolbar({ library }: { library: Library }) {
  return (
    <div className="flex flex-wrap items-center gap-2">
      <div role="group" aria-label="Filtros" className="flex flex-wrap gap-1.5">
        {(Object.keys(filterLabels) as LibraryFilter[]).map((filter) => (
          <button
            key={filter}
            type="button"
            aria-pressed={library.filter === filter}
            onClick={() => library.setFilter(filter)}
            className={cn(
              "h-8 rounded-md border px-3 text-sm font-medium transition-colors duration-120",
              library.filter === filter
                ? "border-foreground bg-foreground text-background"
                : "border-line-control text-nav hover:border-line-control-hover hover:bg-surface-hover",
            )}
          >
            {filterLabels[filter]}
          </button>
        ))}
      </div>

      <label className="relative ml-auto flex items-center gap-2 text-sm text-muted">
        Ordenar por
        <select
          value={library.sort}
          onChange={(event) => library.setSort(event.target.value as LibrarySort)}
          className="h-8 appearance-none rounded-md border border-line-control pr-7.5 pl-2.5 text-foreground"
        >
          {Object.entries(sortLabels).map(([sort, label]) => (
            <option key={sort} value={sort} className="bg-menu text-foreground">
              {label}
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
        aria-label="Visualização"
        className="flex overflow-hidden rounded-md border border-line-control"
      >
        {views.map(({ view, label, icon: Icon }) => (
          <button
            key={view}
            type="button"
            aria-label={label}
            title={label}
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
