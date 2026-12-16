import { useState, type ReactNode } from "react";
import { cn } from "@/lib/cn";
import { screenTitles, type Screen } from "@/lib/screens";
import type { AudioSources } from "@/lib/use-audio-sources";
import { useIsMaximized } from "@/lib/use-is-maximized";
import { Sidebar } from "./sidebar/Sidebar";
import { SidebarResizer } from "./sidebar/SidebarResizer";
import { SIDEBAR_WIDTH } from "./sidebar/sidebar-width";
import { TitleBar } from "./TitleBar";
import { TopBar } from "./TopBar";

type AppShellProps = {
  audioSources: AudioSources;
  screen: Screen;
  onNavigate: (screen: Screen) => void;
  query: string;
  onQueryChange: (query: string) => void;
  children: ReactNode;
};

export function AppShell({
  audioSources,
  screen,
  onNavigate,
  query,
  onQueryChange,
  children,
}: AppShellProps) {
  const [isSidebarExpanded, setIsSidebarExpanded] = useState(true);
  const [sidebarWidth, setSidebarWidth] = useState(SIDEBAR_WIDTH.default);
  const [isResizing, setIsResizing] = useState(false);
  const isMaximized = useIsMaximized();

  return (
    <div
      className={cn(
        "flex h-full flex-col overflow-hidden bg-background bg-window bg-origin-border",
        !isMaximized && "rounded-window border border-window-edge",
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
          screen={screen}
          onNavigate={onNavigate}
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
          <TopBar title={screenTitles[screen]} query={query} onQueryChange={onQueryChange} />
          <main key={screen} className="scroll-area min-h-0 flex-1">{children}</main>
        </div>
      </div>
    </div>
  );
}
