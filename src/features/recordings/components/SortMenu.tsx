import * as DropdownMenu from "@radix-ui/react-dropdown-menu";
import { ArrowDownUp, Check, ChevronDown } from "lucide-react";
import { Button } from "@/components/ui/Button";
import { useI18n } from "@/i18n/i18n";
import { librarySorts, type Library, type LibrarySort } from "../use-library";

/** Chooses the order of the library, in a menu that looks like the one of the filters. */
export function SortMenu({ library }: { library: Library }) {
  const texts = useI18n().t.recordings;
  const current = texts.sorts[library.sort];

  return (
    <div className="flex items-center gap-2 text-sm text-muted">
      <span aria-hidden="true">{texts.sortBy}</span>
      <DropdownMenu.Root modal={false}>
        <DropdownMenu.Trigger asChild>
          <Button size="sm" aria-label={`${texts.sortBy}: ${current}`} className="text-nav">
            <ArrowDownUp size={14} strokeWidth={1.75} aria-hidden="true" />
            {current}
            <ChevronDown size={13} strokeWidth={2} aria-hidden="true" className="text-muted" />
          </Button>
        </DropdownMenu.Trigger>
        <DropdownMenu.Portal>
          <DropdownMenu.Content
            align="end"
            sideOffset={6}
            collisionPadding={12}
            className="z-40 flex min-w-44 flex-col rounded-xl border border-line-strong bg-menu p-1.25 shadow-menu"
          >
            <DropdownMenu.RadioGroup
              value={library.sort}
              onValueChange={(sort) => library.setSort(sort as LibrarySort)}
              className="flex flex-col"
            >
              {librarySorts.map((sort) => (
                <DropdownMenu.RadioItem
                  key={sort}
                  value={sort}
                  className="flex h-8.5 items-center gap-2.5 rounded-md px-2.5 text-md text-soft outline-none data-highlighted:bg-surface-hover data-highlighted:text-foreground data-[state=checked]:text-foreground"
                >
                  <span className="flex-1 truncate">{texts.sorts[sort]}</span>
                  <span className="size-3.5 shrink-0 text-primary">
                    <DropdownMenu.ItemIndicator>
                      <Check size={14} strokeWidth={2.2} aria-hidden="true" />
                    </DropdownMenu.ItemIndicator>
                  </span>
                </DropdownMenu.RadioItem>
              ))}
            </DropdownMenu.RadioGroup>
          </DropdownMenu.Content>
        </DropdownMenu.Portal>
      </DropdownMenu.Root>
    </div>
  );
}
