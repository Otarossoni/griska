import { invoke } from "@tauri-apps/api/core";
import { X } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import { isMetaKey, isModifier, nameModifiers, shortcutOf } from "@/lib/shortcut-keys";
import type { ShortcutAction } from "@/lib/use-shortcuts";
import { useTauriEvent } from "@/lib/use-tauri-event";

type ShortcutFieldProps = {
  action: ShortcutAction;
  /** What the keys do, for screen readers. */
  name: string;
  /** The keys in use. `null` without any. */
  label: string | null;
  onChange: (trigger: string | null) => void;
  onError: (message: string) => void;
  disabled?: boolean;
};

/** Takes the next keys pressed, after a click. */
export function ShortcutField({ action, name, label, onChange, onError, disabled }: ShortcutFieldProps) {
  const texts = useI18n().t.settings.shortcuts;
  const [isCapturing, setIsCapturing] = useState(false);
  const isMetaHeld = useRef(false);
  /** Ctrl, Alt or Meta went down, and no other key came after it. */
  const isMissingKey = useRef(false);

  useEffect(() => {
    if (!isCapturing) return;
    isMetaHeld.current = false;
    isMissingKey.current = false;
    // Otherwise, the keys already chosen would start something.
    void invoke("capture_shortcut", { isCapturing: true });
    return () => void invoke("capture_shortcut", { isCapturing: false });
  }, [isCapturing]);

  // The keys already chosen do not reach the page.
  useTauriEvent<ShortcutAction>("shortcut-pressed", (pressed) => {
    if (!isCapturing) return;
    setIsCapturing(false);
    if (pressed !== action) onError(texts.repeated);
  });

  return (
    <div className="flex items-center gap-1.5">
      {label && !isCapturing && (
        <button
          type="button"
          aria-label={`${texts.remove}: ${name}`}
          title={texts.remove}
          disabled={disabled}
          onClick={() => onChange(null)}
          className="rounded-sm p-1.5 text-muted transition-colors duration-120 hover:bg-surface-hover hover:text-foreground disabled:opacity-50"
        >
          <X size={14} strokeWidth={2} aria-hidden="true" />
        </button>
      )}
      <button
        type="button"
        aria-label={`${name}: ${isCapturing ? texts.press : (label ?? texts.none)}`}
        title={isCapturing ? nameModifiers(texts.pressHelp) : undefined}
        disabled={disabled}
        onClick={() => setIsCapturing(true)}
        onBlur={() => setIsCapturing(false)}
        onKeyDown={(event) => {
          if (!isCapturing) return;
          event.preventDefault();
          event.stopPropagation();
          if (isMetaKey(event)) isMetaHeld.current = true;
          if (event.key !== "Shift") isMissingKey.current = isModifier(event);
          if (event.key === "Escape") return setIsCapturing(false);
          const trigger = shortcutOf(event, isMetaHeld.current);
          if (!trigger) return;
          setIsCapturing(false);
          onChange(trigger);
        }}
        onKeyUp={(event) => {
          if (isMetaKey(event)) isMetaHeld.current = false;
          if (!isCapturing) return;
          // Space would press the button again.
          event.preventDefault();
          const isHeld = event.ctrlKey || event.altKey || event.metaKey || isMetaHeld.current;
          if (!isMissingKey.current || isHeld) return;
          isMissingKey.current = false;
          // The system gives the keys of another program only to it.
          onError(nameModifiers(texts.notReceived));
        }}
        className={cn(
          "h-8.5 min-w-44 rounded-md border bg-surface px-3 text-center text-md transition-colors duration-120 disabled:opacity-50",
          isCapturing
            ? "border-primary text-primary"
            : "border-line-control hover:border-line-control-hover",
          !label && !isCapturing && "text-muted",
        )}
      >
        {isCapturing ? texts.press : (label ?? texts.none)}
      </button>
    </div>
  );
}
