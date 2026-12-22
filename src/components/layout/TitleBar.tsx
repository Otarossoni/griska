import { invoke, isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Minus, PanelLeft, Square, X } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import { hasNativeControls } from "@/lib/native-controls";
import { GriskaMark } from "./GriskaMark";

type TitleBarProps = {
  isSidebarExpanded?: boolean;
  /** Without it, there is no sidebar to toggle. */
  onToggleSidebar?: () => void;
  /** For a small window of fixed size: only the buttons that make sense in it. */
  isCompact?: boolean;
};

const controlClass =
  "grid h-full w-11 place-items-center text-window-control -outline-offset-2 hover:bg-foreground/7";

/** Does nothing in the browser, where there is no app window to control. */
function controlWindow(action: "toggleMaximize" | "close") {
  if (isTauri()) void getCurrentWindow()[action]();
}

/** Through Rust, which then shows the pill. */
function minimize() {
  if (isTauri()) void invoke("minimize_window");
}

export function TitleBar({ isSidebarExpanded = false, onToggleSidebar, isCompact = false }: TitleBarProps) {
  const { t } = useI18n();
  const toggleLabel = isSidebarExpanded ? t.window.collapseSidebar : t.window.expandSidebar;

  return (
    <div
      data-tauri-drag-region
      className={cn(
        "flex h-8.5 shrink-0 items-center",
        // Room for the buttons of macOS.
        hasNativeControls() ? "pl-20" : "pl-3",
      )}
    >
      {!isCompact && <GriskaMark />}
      {onToggleSidebar && (
        <button
          type="button"
          onClick={onToggleSidebar}
          aria-label={toggleLabel}
          aria-expanded={isSidebarExpanded}
          title={toggleLabel}
          className="ml-3 grid h-6 w-7 place-items-center rounded-sm text-subtle hover:bg-foreground/7"
        >
          <PanelLeft size={15} strokeWidth={1.75} aria-hidden="true" />
        </button>
      )}

      {!hasNativeControls() && (
        <div className="ml-auto flex h-full">
          <button
            type="button"
            aria-label={t.window.minimize}
            onClick={minimize}
            className={controlClass}
          >
            <Minus size={13} strokeWidth={1.6} aria-hidden="true" />
          </button>
          {!isCompact && (
            <button
              type="button"
              aria-label={t.window.maximize}
              onClick={() => controlWindow("toggleMaximize")}
              className={controlClass}
            >
              <Square size={11} strokeWidth={2} aria-hidden="true" />
            </button>
          )}
          <button
            type="button"
            aria-label={t.window.close}
            onClick={() => controlWindow("close")}
            className="grid h-full w-11 place-items-center text-window-control -outline-offset-2 hover:bg-danger hover:text-white"
          >
            <X size={13} strokeWidth={1.6} aria-hidden="true" />
          </button>
        </div>
      )}
    </div>
  );
}
