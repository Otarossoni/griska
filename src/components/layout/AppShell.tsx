import { useState, type ReactNode } from "react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import { hasNativeControls } from "@/lib/native-controls";
import type { Notice } from "@/lib/notices";
import type { Recording } from "@/lib/recording";
import type { Screen } from "@/lib/screens";
import type { AudioSources } from "@/lib/use-audio-sources";
import { useIsMaximized } from "@/lib/use-is-maximized";
import type { Recorder } from "@/lib/use-recorder";
import { CloseChoiceDialog } from "./CloseChoiceDialog";
import { CloseDialog } from "./CloseDialog";
import { DiscardDialog } from "./DiscardDialog";
import { Notices } from "./Notices";
import { RecordingBar } from "./RecordingBar";
import { Sidebar } from "./sidebar/Sidebar";
import { SidebarResizer } from "./sidebar/SidebarResizer";
import { SIDEBAR_WIDTH } from "./sidebar/sidebar-width";
import { StopDialog } from "./StopDialog";
import { TitleBar } from "./TitleBar";
import { TopBar } from "./TopBar";

type AppShellProps = {
  audioSources: AudioSources;
  recorder: Recorder;
  isDictating: boolean;
  recordings: Recording[];
  notices: Notice[];
  onDismissNotice: (id: number) => void;
  screen: Screen;
  /** Title of the recording that is open, if any. */
  openTitle: string | undefined;
  onNavigate: (screen: Screen) => void;
  onOpenRecording: (id: string) => void;
  onOpenStorage: () => void;
  query: string;
  onQueryChange: (query: string) => void;
  children: ReactNode;
};

export function AppShell({
  audioSources,
  recorder,
  isDictating,
  recordings,
  notices,
  onDismissNotice,
  screen,
  openTitle,
  onNavigate,
  onOpenRecording,
  onOpenStorage,
  query,
  onQueryChange,
  children,
}: AppShellProps) {
  const [isSidebarExpanded, setIsSidebarExpanded] = useState(true);
  const [sidebarWidth, setSidebarWidth] = useState(SIDEBAR_WIDTH.default);
  const [isResizing, setIsResizing] = useState(false);
  const isMaximized = useIsMaximized();
  const { t } = useI18n();
  const isHomeVisible = screen === "home" && openTitle === undefined;

  return (
    <div
      className={cn(
        "flex h-full flex-col overflow-hidden bg-background bg-window bg-origin-border",
        // macOS draws the edge and the corners of its windows.
        !isMaximized && !hasNativeControls() && "rounded-window border border-window-edge",
      )}
    >
      <TitleBar
        isSidebarExpanded={isSidebarExpanded}
        onToggleSidebar={() => setIsSidebarExpanded((expanded) => !expanded)}
      />
      <div className="flex min-h-0 flex-1 border-t border-line-subtle">
        <Sidebar
          isExpanded={isSidebarExpanded}
          width={sidebarWidth}
          isResizing={isResizing}
          audioSources={audioSources}
          recordings={recordings}
          isRecording={recorder.state.status === "recording"}
          isDictating={isDictating}
          screen={screen}
          onNavigate={onNavigate}
          onOpenRecording={onOpenRecording}
          onOpenStorage={onOpenStorage}
        />
        {isSidebarExpanded && (
          <SidebarResizer
            width={sidebarWidth}
            isResizing={isResizing}
            onWidthChange={setSidebarWidth}
            onResizingChange={setIsResizing}
          />
        )}
        <div className="flex min-w-0 flex-1 flex-col">
          <TopBar
            title={openTitle ?? t.screens[screen]}
            parent={
              openTitle === undefined
                ? undefined
                : { title: t.screens.recordings, onOpen: () => onNavigate("recordings") }
            }
            recorder={recorder}
            hasRecordingActions={screen !== "dictation" || openTitle !== undefined}
            query={query}
            onQueryChange={onQueryChange}
          />
          {recorder.state.status === "recording" && !isHomeVisible && (
            <RecordingBar
              recording={recorder.state}
              recorder={recorder}
            />
          )}
          <main key={screen} className="scroll-area min-h-0 flex-1">{children}</main>
        </div>
      </div>
      <StopDialog question={recorder.stopQuestion} />
      <DiscardDialog question={recorder.discardQuestion} />
      <CloseDialog />
      <CloseChoiceDialog />
      <Notices notices={notices} onDismiss={onDismissNotice} />
    </div>
  );
}
