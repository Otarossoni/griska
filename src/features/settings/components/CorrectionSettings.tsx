import { ArrowRight, Plus, Trash2 } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { Button } from "@/components/ui/Button";
import { useI18n } from "@/i18n/i18n";
import type { Correction } from "@/lib/use-settings";
import { SettingsCard } from "./SettingsCard";

const MAX_LENGTH = 100;

type CorrectionSettingsProps = {
  /** `undefined` while loading. */
  corrections: Correction[] | undefined;
  onChange: (next: Correction[]) => void;
};

/** How `from` is compared in Rust, apart from the spaces between words. */
const key = (from: string) => from.trim().toLowerCase();

const isEmpty = ({ from, to }: Correction) => from.trim() === "" && to.trim() === "";

const isSame = (a: Correction[], b: Correction[]) =>
  a.length === b.length && a.every((row, index) => row.from === b[index]?.from && row.to === b[index]?.to);

/**
 * Words that the model gets wrong. Saved on Enter or on leaving a field, and not on every key. A
 * row left with both sides empty is dropped when the focus leaves the list.
 */
export function CorrectionSettings({ corrections, onChange }: CorrectionSettingsProps) {
  const texts = useI18n().t.settings.corrections;
  /** `undefined` when nothing is being edited. */
  const [draft, setDraft] = useState<Correction[]>();
  /** The row whose first field takes the focus, after it is added. */
  const [focused, setFocused] = useState<number>();
  const list = useRef<HTMLUListElement>(null);

  const rows = draft ?? corrections ?? [];

  useEffect(() => {
    if (focused === undefined) return;
    list.current?.querySelectorAll<HTMLInputElement>("input")[focused * 2]?.focus();
    setFocused(undefined);
  }, [focused]);

  function commit(next: Correction[]) {
    setDraft(undefined);
    if (!isSame(next, corrections ?? [])) onChange(next);
  }

  function edit(index: number, change: Partial<Correction>) {
    setDraft(rows.map((row, at) => (at === index ? { ...row, ...change } : row)));
  }

  function add() {
    setDraft([...rows, { from: "", to: "" }]);
    setFocused(rows.length);
  }

  /** Whether an earlier row already has the same `from`, which then wins. */
  function isRepeated(index: number) {
    const from = key(rows[index]?.from ?? "");
    return from !== "" && rows.slice(0, index).some((row) => key(row.from) === from);
  }

  return (
    <SettingsCard>
      <div className="flex flex-col gap-3 py-3.75">
        <div className="flex flex-col gap-0.75">
          <span className="text-base font-semibold">{texts.title}</span>
          <span className="text-sm leading-[1.45] text-muted">{texts.help}</span>
        </div>
        {rows.length === 0 ? (
          <span className="text-sm text-subtle">{texts.empty}</span>
        ) : (
          <ul
            ref={list}
            className="flex flex-col gap-2"
            onBlur={(event) => {
              const isLeaving = !event.currentTarget.contains(event.relatedTarget);
              commit(isLeaving ? rows.filter((row) => !isEmpty(row)) : rows);
            }}
          >
            {rows.map((row, index) => (
              // Rows have no identity of their own, and only the last one is ever added.
              <li key={index} className="flex flex-col gap-1">
                <div className="flex items-center gap-2">
                  {(["from", "to"] as const).map((side, position) => (
                    <div key={side} className="contents">
                      {position === 1 && (
                        <ArrowRight
                          size={15}
                          strokeWidth={1.9}
                          aria-hidden="true"
                          className="shrink-0 text-muted"
                        />
                      )}
                      <input
                        type="text"
                        aria-label={texts[side]}
                        placeholder={texts[side]}
                        value={row[side]}
                        maxLength={MAX_LENGTH}
                        spellCheck={false}
                        onChange={(event) => edit(index, { [side]: event.target.value })}
                        onKeyDown={(event) => {
                          if (event.nativeEvent.isComposing) return;
                          if (event.key === "Enter") commit(rows);
                          if (event.key === "Escape" && draft !== undefined) setDraft(undefined);
                        }}
                        className="h-8.5 min-w-0 flex-1 rounded-md border border-line-control bg-surface px-3 text-md transition-colors duration-120 hover:border-line-control-hover"
                      />
                    </div>
                  ))}
                  <Button
                    variant="ghost"
                    size="icon"
                    aria-label={texts.remove}
                    title={texts.remove}
                    onClick={() => commit(rows.filter((_, at) => at !== index))}
                  >
                    <Trash2 size={15} strokeWidth={1.9} aria-hidden="true" />
                  </Button>
                </div>
                {isRepeated(index) && <span className="text-sm text-warning">{texts.repeated}</span>}
              </li>
            ))}
          </ul>
        )}
        <Button size="sm" className="self-start" disabled={corrections === undefined} onClick={add}>
          <Plus size={14} strokeWidth={1.9} aria-hidden="true" />
          {texts.add}
        </Button>
      </div>
    </SettingsCard>
  );
}
