import * as Dialog from "@radix-ui/react-dialog";
import { ChevronRight } from "lucide-react";
import { useEffect, useState } from "react";
import { Button } from "@/components/ui/Button";
import { useI18n } from "@/i18n/i18n";

type Item = {
  name: string;
  /** Empty when it has none to show. */
  version: string;
  license: string;
  /** Positions in `texts` of the list. */
  texts: number[];
};

/** Written by scripts/licenses.mjs. */
type LicenseList = { featured: Item[]; others: Item[]; texts: string[] };

export function LicensesSettings() {
  const { t } = useI18n();
  const texts = t.settings.licenses;
  const [list, setList] = useState<LicenseList>();
  const [hasFailed, setHasFailed] = useState(false);
  const [search, setSearch] = useState("");
  const [selected, setSelected] = useState<Item>();

  useEffect(() => {
    // Large, so it only loads here.
    import("../licenses.json").then(
      (module) => setList(module.default),
      () => setHasFailed(true),
    );
  }, []);

  if (!list) {
    return (
      <span role="status" className="text-md text-muted">
        {hasFailed ? texts.failed : texts.loading}
      </span>
    );
  }

  const term = search.trim().toLowerCase();
  const found = list.others.filter(({ name }) => name.toLowerCase().includes(term));

  return (
    <>
      <ItemList items={list.featured} onSelect={setSelected} />
      <input
        type="search"
        aria-label={texts.search}
        placeholder={texts.search}
        value={search}
        spellCheck={false}
        onChange={(event) => setSearch(event.target.value)}
        className="h-8.5 w-72 max-w-full rounded-md border border-line-control bg-surface px-3 text-md transition-colors duration-120 hover:border-line-control-hover"
      />
      {found.length > 0 ? (
        <ItemList items={found} onSelect={setSelected} />
      ) : (
        <span role="status" className="text-md text-muted">
          {texts.empty}
        </span>
      )}
      <Dialog.Root
        open={selected !== undefined}
        onOpenChange={(isOpen) => !isOpen && setSelected(undefined)}
      >
        <Dialog.Portal>
          <Dialog.Overlay className="fixed inset-0 z-40 bg-overlay" />
          <Dialog.Content
            aria-describedby={undefined}
            className="fixed top-1/2 left-1/2 z-50 flex max-h-[80vh] w-170 max-w-[90vw] -translate-1/2 flex-col gap-3 rounded-xl border border-line-strong bg-menu p-5 shadow-menu"
          >
            <div className="flex flex-col gap-0.75">
              <Dialog.Title className="text-xl font-semibold">
                {selected?.name} {selected?.version}
              </Dialog.Title>
              <span className="text-sm text-muted">{selected?.license}</span>
            </div>
            {/* Focusable, to scroll with the keyboard. */}
            <div
              tabIndex={0}
              role="region"
              aria-label={selected?.license}
              className="scroll-area min-h-0 rounded-lg border border-line bg-surface px-4"
            >
              {selected?.texts.map((index) => (
                <pre
                  key={index}
                  className="border-t border-line-subtle py-4 font-sans text-sm leading-[1.55] wrap-anywhere whitespace-pre-wrap text-soft select-text first:border-t-0"
                >
                  {list.texts[index]}
                </pre>
              ))}
            </div>
            <Dialog.Close asChild>
              <Button className="self-end">{t.common.close}</Button>
            </Dialog.Close>
          </Dialog.Content>
        </Dialog.Portal>
      </Dialog.Root>
    </>
  );
}

type ItemListProps = { items: Item[]; onSelect: (item: Item) => void };

function ItemList({ items, onSelect }: ItemListProps) {
  return (
    <ul className="flex flex-col divide-y divide-line-subtle overflow-hidden rounded-xl border border-line bg-surface-translucent">
      {items.map((item) => (
        <li key={`${item.name} ${item.version}`}>
          <button
            type="button"
            onClick={() => onSelect(item)}
            className="flex w-full items-center gap-3 px-4.5 py-2.75 text-left -outline-offset-2 transition-colors duration-120 hover:bg-surface-hover"
          >
            <span className="min-w-0 flex-1 text-base font-medium wrap-anywhere">
              {item.name} <span className="text-sm font-normal text-muted">{item.version}</span>
            </span>
            <span className="max-w-1/2 text-right text-sm text-muted">{item.license}</span>
            <ChevronRight size={14} aria-hidden="true" className="shrink-0 text-faint" />
          </button>
        </li>
      ))}
    </ul>
  );
}
