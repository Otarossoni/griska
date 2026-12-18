import { useRef, type KeyboardEvent, type PointerEvent } from "react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import { SIDEBAR_WIDTH, clampSidebarWidth } from "./sidebar-width";

const KEYBOARD_STEP = 10;

type SidebarResizerProps = {
  width: number;
  isResizing: boolean;
  onWidthChange: (width: number) => void;
  onResizingChange: (isResizing: boolean) => void;
};

/** Drag handle over the sidebar divider. Double click restores the default width. */
export function SidebarResizer({
  width,
  isResizing,
  onWidthChange,
  onResizingChange,
}: SidebarResizerProps) {
  const dragStart = useRef({ pointerX: 0, width: 0 });
  const { t } = useI18n();

  function handlePointerDown(event: PointerEvent<HTMLDivElement>) {
    if (event.button !== 0) return;
    event.currentTarget.setPointerCapture(event.pointerId);
    dragStart.current = { pointerX: event.clientX, width };
    onResizingChange(true);
  }

  function handlePointerMove(event: PointerEvent<HTMLDivElement>) {
    if (!isResizing) return;
    const { pointerX, width: startWidth } = dragStart.current;
    onWidthChange(clampSidebarWidth(startWidth + event.clientX - pointerX));
  }

  function handleKeyDown(event: KeyboardEvent<HTMLDivElement>) {
    const nextWidth = {
      ArrowLeft: width - KEYBOARD_STEP,
      ArrowRight: width + KEYBOARD_STEP,
      Home: SIDEBAR_WIDTH.min,
      End: SIDEBAR_WIDTH.max,
    }[event.key];
    if (nextWidth === undefined) return;
    event.preventDefault();
    onWidthChange(clampSidebarWidth(nextWidth));
  }

  return (
    <div
      role="separator"
      aria-orientation="vertical"
      aria-label={t.window.resizeSidebar}
      aria-valuenow={width}
      aria-valuemin={SIDEBAR_WIDTH.min}
      aria-valuemax={SIDEBAR_WIDTH.max}
      tabIndex={0}
      onPointerDown={handlePointerDown}
      onPointerMove={handlePointerMove}
      onLostPointerCapture={() => onResizingChange(false)}
      onDoubleClick={() => onWidthChange(SIDEBAR_WIDTH.default)}
      onKeyDown={handleKeyDown}
      className={cn(
        // The negative margins let the 8px grab area overlap the 1px divider.
        "relative z-10 -mx-1 w-2 shrink-0 cursor-col-resize touch-none outline-none",
        "after:absolute after:inset-y-0 after:left-0.75 after:w-px after:transition-colors",
        isResizing
          ? "after:bg-primary"
          : "hover:after:bg-line-control-hover focus-visible:after:bg-primary",
      )}
    />
  );
}
