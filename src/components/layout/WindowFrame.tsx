import type { ComponentProps, ReactNode } from "react";
import { cn } from "@/lib/cn";
import { hasNativeControls } from "@/lib/native-controls";
import type { Notice } from "@/lib/notices";
import { useIsMaximized } from "@/lib/use-is-maximized";
import { CloseChoiceDialog } from "./CloseChoiceDialog";
import { CloseDialog } from "./CloseDialog";
import { Notices } from "./Notices";
import { TitleBar } from "./TitleBar";

type WindowFrameProps = ComponentProps<typeof TitleBar> & {
  notices: Notice[];
  onDismissNotice: (id: number) => void;
  children?: ReactNode;
};

/** What the main window always has: its edge, its buttons, the notices and the questions on closing. */
export function WindowFrame({ notices, onDismissNotice, children, ...titleBar }: WindowFrameProps) {
  const isMaximized = useIsMaximized();
  return (
    <div
      className={cn(
        "flex h-full flex-col overflow-hidden bg-background bg-window bg-origin-border",
        // macOS draws the edge and the corners of its windows.
        !isMaximized && !hasNativeControls() && "rounded-window border border-window-edge",
      )}
    >
      <TitleBar {...titleBar} />
      {children}
      <CloseDialog />
      <CloseChoiceDialog />
      <Notices notices={notices} onDismiss={onDismissNotice} />
    </div>
  );
}
