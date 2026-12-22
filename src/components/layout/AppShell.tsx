import { useState, type ReactNode } from "react";
import { useI18n } from "@/i18n/i18n";
import type { Notice } from "@/lib/notices";
import type { Recording } from "@/lib/recording";
import type { Screen } from "@/lib/screens";
import type { AudioSources } from "@/lib/use-audio-sources";
import type { Recorder } from "@/lib/use-recorder";
import { DiscardDialog } from "./DiscardDialog";
import { RecordingBar } from "./RecordingBar";
import { Sidebar } from "./sidebar/Sidebar";
import { SidebarResizer } from "./sidebar/SidebarResizer";
import { SIDEBAR_WIDTH } from "./sidebar/sidebar-width";
import { StopDialog } from "./StopDialog";
import { TopBar } from "./TopBar";
import { WindowFrame } from "./WindowFrame";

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
  const { t } = useI18n();
  const isHomeVisible = screen === "home" && openTitle === undefined;

  return (
    <WindowFrame
      isSidebarExpanded={isSidebarExpanded}
      onToggleSidebar={() => setIsSidebarExpanded((expanded) => !expanded)}
      notices={notices}
      onDismissNotice={onDismissNotice}
    >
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
    </WindowFrame>
  );
}
