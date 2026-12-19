import * as Popover from "@radix-ui/react-popover";
import { Info } from "lucide-react";
import { useRef, useState } from "react";
import { useI18n } from "@/i18n/i18n";
import { useTextHistory } from "@/lib/use-text-history";
import { useTitlePreview } from "@/lib/use-title-preview";
import { SettingRow } from "./SettingsCard";

/** The same as the limit of a title in Rust. */
const MAX_LENGTH = 120;

const variables = ["date", "time"] as const;

type TitlePatternRowProps = {
  /** Empty follows the default one. `undefined` while loading. */
  pattern: string | undefined;
  onChange: (pattern: string) => void;
};

/** Title of the next recordings. Saved on Enter or on leaving the field, and not on every key. */
export function TitlePatternRow({ pattern, onChange }: TitlePatternRowProps) {
  const { t } = useI18n();
  const texts = t.settings;
  /** `undefined` when the field is not being edited. */
  const [draft, setDraft] = useState<string>();
  const preview = useTitlePreview(draft ?? pattern ?? "");
  /** Where a variable goes, since the field loses the focus to the list. At the end by default. */
  const selection = useRef<[start: number, end: number]>(undefined);

  const history = useTextHistory();

  const isLoading = pattern === undefined || preview === undefined;
  const value = isLoading ? "" : (draft ?? (pattern || preview.defaultPattern));

  function commit(next: string) {
    setDraft(undefined);
    const trimmed = next.trim();
    // The default one is saved as empty, to go on following the language.
    const saved = trimmed === preview?.defaultPattern ? "" : trimmed;
    if (saved !== pattern) onChange(saved);
  }

  function insert(variable: string) {
    const [start, end] = selection.current ?? [value.length, value.length];
    const next = value.slice(0, start) + variable + value.slice(end);
    if (next.length > MAX_LENGTH) return;
    const cursor = start + variable.length;
    selection.current = [cursor, cursor];
    history.record(value);
    commit(next);
  }

  return (
    <SettingRow
      label={texts.titlePattern}
      labelAction={
        <Popover.Root>
          <Popover.Trigger
            disabled={isLoading}
            aria-label={texts.titleVariables.label}
            title={texts.titleVariables.label}
            className="-m-1 rounded-sm p-1 text-muted transition-colors duration-120 hover:text-foreground"
          >
            <Info size={14} strokeWidth={1.9} aria-hidden="true" />
          </Popover.Trigger>
          <Popover.Portal>
            <Popover.Content
              align="start"
              sideOffset={6}
              collisionPadding={12}
              aria-label={texts.titleVariables.label}
              onKeyDown={(event) => {
                const next = history.onKey(event, value);
                if (next === undefined) return;
                selection.current = undefined;
                commit(next);
              }}
              className="z-40 flex w-96 flex-col rounded-lg border border-line-strong bg-menu p-1.25 shadow-menu outline-none"
            >
              <span className="px-2.5 py-2 text-sm text-muted">{texts.titleVariables.help}</span>
              {variables.map((variable) => (
                <button
                  key={variable}
                  type="button"
                  onClick={() => insert(`{${variable}}`)}
                  className="flex min-h-8.5 items-center gap-3 rounded-sm px-2.5 py-1.5 text-left text-sm text-soft -outline-offset-2 hover:bg-surface-hover hover:text-foreground"
                >
                  <code className="w-12 shrink-0 text-primary">{`{${variable}}`}</code>
                  <span className="min-w-0 flex-1">{texts.titleVariables[variable]}</span>
                  <span className="shrink-0 text-muted">{preview?.[variable]}</span>
                </button>
              ))}
            </Popover.Content>
          </Popover.Portal>
        </Popover.Root>
      }
      help={
        !isLoading && (
          <span className="wrap-anywhere">{texts.titleExample(preview.title)}</span>
        )
      }
    >
      <input
        type="text"
        aria-label={texts.titlePattern}
        value={value}
        maxLength={MAX_LENGTH}
        disabled={isLoading}
        spellCheck={false}
        onChange={(event) => {
          history.record(value, true);
          setDraft(event.target.value);
        }}
        onKeyDown={(event) => {
          if (event.nativeEvent.isComposing) return;
          if (event.key === "Enter") commit(value);
          if (event.key === "Escape" && draft !== undefined) {
            history.record(value);
            setDraft(undefined);
          }
          const next = history.onKey(event, value);
          if (next !== undefined) setDraft(next);
        }}
        onBlur={({ target }) => {
          selection.current = [
            target.selectionStart ?? value.length,
            target.selectionEnd ?? value.length,
          ];
          if (draft !== undefined) commit(draft);
        }}
        className="h-8.5 w-72 max-w-full rounded-md border border-line-control bg-surface px-3 text-md transition-colors duration-120 hover:border-line-control-hover disabled:opacity-50"
      />
    </SettingRow>
  );
}
