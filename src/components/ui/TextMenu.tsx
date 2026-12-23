import { invoke } from "@tauri-apps/api/core";
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import { type TextField, type TextTarget, textTargetOf } from "@/lib/context-menu";

/** Kept between the menu and the edges of the window. */
const MARGIN = 8;

type Item = { label: string; isDisabled: boolean; run: () => Promise<void> };

type TextMenuProps = {
  onFailure: (message: string) => void;
};

/** The menu of the right button, on a selected text or on a field. */
export function TextMenu({ onFailure }: TextMenuProps) {
  const { t } = useI18n();
  const [open, setOpen] = useState<TextTarget & { x: number; y: number }>();
  const [active, setActive] = useState(-1);
  const menu = useRef<HTMLDivElement>(null);

  useEffect(() => {
    function handle(event: MouseEvent) {
      if (menu.current?.contains(event.target as Node)) return;
      const target = textTargetOf(event.target);
      setActive(-1);
      setOpen(target && { ...target, x: event.clientX, y: event.clientY });
    }
    document.addEventListener("contextmenu", handle);
    return () => document.removeEventListener("contextmenu", handle);
  }, []);

  const items = open ? itemsOf(open) : [];

  function itemsOf({ text, field }: TextTarget): Item[] {
    const copy = () => invoke<void>("copy_text", { text });
    const copyItem = { label: t.common.copy, isDisabled: !text, run: copy };
    if (!field) return [copyItem];
    return [
      {
        label: t.common.cut,
        isDisabled: !text || field.readOnly,
        run: async () => {
          await copy();
          edit(field, "delete");
        },
      },
      copyItem,
      {
        label: t.common.paste,
        isDisabled: field.readOnly,
        run: async () => {
          const pasted = await invoke<string>("read_copied_text");
          const isSingleLine = field instanceof HTMLInputElement;
          const text = isSingleLine ? pasted.replace(/[\r\n]+/g, " ") : pasted;
          if (text) edit(field, "insertText", text);
        },
      },
    ];
  }

  function choose(item: Item | undefined) {
    if (!item || item.isDisabled) return;
    setOpen(undefined);
    item.run().catch((error: unknown) => onFailure(String(error)));
  }

  function handleKey(event: KeyboardEvent) {
    // A dialog around the field would close, or the field would take the key.
    const take = () => {
      event.preventDefault();
      event.stopPropagation();
    };
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      take();
      const step = event.key === "ArrowDown" ? 1 : -1;
      const enabled = items.flatMap((item, index) => (item.isDisabled ? [] : [index]));
      const from = enabled.indexOf(active);
      const next = from === -1 && step === -1 ? enabled.length - 1 : from + step;
      setActive(enabled[(next + enabled.length) % enabled.length] ?? -1);
    } else if (event.key === "Enter" && active !== -1) {
      take();
      choose(items[active]);
    } else {
      if (event.key === "Escape") take();
      setOpen(undefined);
    }
  }
  const latestKey = useRef(handleKey);
  latestKey.current = handleKey;

  useEffect(() => {
    if (!open) return;
    const close = () => setOpen(undefined);
    const closeOutside = (event: Event) => {
      if (!menu.current?.contains(event.target as Node)) close();
    };
    const onKey = (event: KeyboardEvent) => latestKey.current(event);
    window.addEventListener("pointerdown", closeOutside, true);
    window.addEventListener("keydown", onKey, true);
    window.addEventListener("wheel", close, true);
    window.addEventListener("resize", close);
    window.addEventListener("blur", close);
    return () => {
      window.removeEventListener("pointerdown", closeOutside, true);
      window.removeEventListener("keydown", onKey, true);
      window.removeEventListener("wheel", close, true);
      window.removeEventListener("resize", close);
      window.removeEventListener("blur", close);
    };
  }, [open]);

  // Before it is painted, so that it is never seen out of the window.
  useLayoutEffect(() => {
    if (!open || !menu.current) return;
    const { offsetWidth, offsetHeight, style } = menu.current;
    style.left = `${Math.max(MARGIN, Math.min(open.x, window.innerWidth - offsetWidth - MARGIN))}px`;
    style.top = `${Math.max(MARGIN, Math.min(open.y, window.innerHeight - offsetHeight - MARGIN))}px`;
  }, [open]);

  if (!open) return null;
  return createPortal(
    <div
      ref={menu}
      role="menu"
      // A dialog around the field would take it as a click outside, and close.
      onPointerDown={(event) => event.stopPropagation()}
      // The focus stays in the field: some save what is typed when they lose it.
      onMouseDown={(event) => event.preventDefault()}
      className="pointer-events-auto fixed z-60 flex min-w-36 flex-col rounded-xl border border-line-strong bg-menu p-1.25 shadow-menu"
    >
      {items.map((item, index) => (
        <button
          key={item.label}
          type="button"
          role="menuitem"
          tabIndex={-1}
          disabled={item.isDisabled}
          onPointerEnter={() => setActive(index)}
          onPointerLeave={() => setActive(-1)}
          onClick={() => choose(item)}
          className={cn(
            "flex h-8.5 items-center rounded-md px-2.5 text-md text-soft disabled:opacity-40",
            index === active && !item.isDisabled && "bg-surface-hover text-foreground",
          )}
        >
          {item.label}
        </button>
      ))}
    </div>,
    document.body,
  );
}

/** As if typed, so that the field knows about it and can undo it. */
function edit(field: TextField, command: "delete" | "insertText", text?: string) {
  if (!field.isConnected) return;
  if (document.activeElement !== field) field.focus();
  document.execCommand(command, false, text);
}
