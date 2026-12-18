import { LayoutGrid, List } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import type { Library } from "../use-library";
import { FilterMenu } from "./FilterMenu";
import { SortMenu } from "./SortMenu";

const views = [
  { view: "grid", icon: LayoutGrid },
  { view: "list", icon: List },
] as const;

export function LibraryToolbar({ library }: { library: Library }) {
  const texts = useI18n().t.recordings;
  return (
    <div className="flex flex-wrap items-center gap-2">
      <FilterMenu library={library} />

      <div className="ml-auto">
        <SortMenu library={library} />
      </div>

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
