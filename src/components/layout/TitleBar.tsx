import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Minus, PanelLeft, Square, X } from "lucide-react";
import { GriskaMark } from "./GriskaMark";

type TitleBarProps = {
  isSidebarExpanded: boolean;
  onToggleSidebar: () => void;
};

const controlClass =
  "grid h-full w-11 place-items-center text-window-control -outline-offset-2 hover:bg-foreground/7";

/** Does nothing in the browser, where there is no app window to control. */
function controlWindow(action: "minimize" | "toggleMaximize" | "close") {
  if (isTauri()) void getCurrentWindow()[action]();
}

export function TitleBar({ isSidebarExpanded, onToggleSidebar }: TitleBarProps) {
  const toggleLabel = isSidebarExpanded ? "Recolher barra lateral" : "Expandir barra lateral";

  return (
    <div data-tauri-drag-region className="flex h-8.5 shrink-0 items-center pl-3">
      <GriskaMark />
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

      <div className="ml-auto flex h-full">
        <button
          type="button"
          aria-label="Minimizar"
          onClick={() => controlWindow("minimize")}
          className={controlClass}
        >
          <Minus size={13} strokeWidth={1.6} aria-hidden="true" />
        </button>
        <button
          type="button"
          aria-label="Maximizar ou restaurar"
          onClick={() => controlWindow("toggleMaximize")}
          className={controlClass}
        >
          <Square size={11} strokeWidth={2} aria-hidden="true" />
        </button>
        <button
          type="button"
          aria-label="Fechar"
          onClick={() => controlWindow("close")}
          className="grid h-full w-11 place-items-center text-window-control -outline-offset-2 hover:bg-danger hover:text-white"
        >
          <X size={13} strokeWidth={1.6} aria-hidden="true" />
        </button>
      </div>
    </div>
  );
}
