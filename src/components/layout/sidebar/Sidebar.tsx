import { Captions, House, Library, Settings, type LucideIcon } from "lucide-react";
import { Waveform } from "@/components/ui/Waveform";
import { cn } from "@/lib/cn";
import { describeReadiness } from "@/lib/describe-readiness";
import { recordingTone, type Recording } from "@/lib/recording";
import type { Screen } from "@/lib/screens";
import type { AudioSources } from "@/lib/use-audio-sources";
import { ModelDownloadIndicator } from "./ModelDownloadIndicator";
import { RecordingStatus } from "./RecordingStatus";
import { SidebarDevice } from "./SidebarDevice";
import { SidebarItem } from "./SidebarItem";
import { StorageIndicator } from "./StorageIndicator";

type NavItem = {
  label: string;
  icon: LucideIcon;
  screen: Screen;
};

const navItems: NavItem[] = [
  { label: "Início", icon: House, screen: "home" },
  { label: "Gravações", icon: Library, screen: "recordings" },
  { label: "Ditado", icon: Captions, screen: "dictation" },
  { label: "Configurações", icon: Settings, screen: "settings" },
];

const RECENT_LIMIT = 4;
/** More bars than this merge into a blob at the thumbnail size. */
const THUMBNAIL_BARS = 4;

function SectionLabel({ children }: { children: string }) {
  return <h2 className="mx-2.5 mt-5.5 mb-2 text-xs text-subtle">{children}</h2>;
}

type SidebarProps = {
  isExpanded: boolean;
  /** Width in pixels while expanded. */
  width: number;
  isResizing: boolean;
  audioSources: AudioSources;
  isRecording: boolean;
  isDictating: boolean;
  recordings: Recording[];
  screen: Screen;
  onNavigate: (screen: Screen) => void;
  onOpenRecording: (id: string) => void;
};

export function Sidebar({
  isExpanded,
  width,
  isResizing,
  audioSources,
  isRecording,
  isDictating,
  recordings,
  screen,
  onNavigate,
  onOpenRecording,
}: SidebarProps) {
  return (
    <aside
      className={cn(
        "@container flex shrink-0 flex-col overflow-hidden border-r border-line-subtle",
        !isExpanded && "w-16",
        // Animates collapsing only; while dragging, the width must follow the pointer.
        !isResizing && "transition-[width] duration-200",
      )}
      style={isExpanded ? { width } : undefined}
    >
      <RecordingStatus isExpanded={isExpanded} readiness={describeReadiness(audioSources)} isRecording={isRecording} />

      <div className="scroll-area flex min-h-0 flex-1 flex-col px-2.5 py-3.5">
        <nav aria-label="Navegação principal" className="flex flex-col gap-0.5">
          {navItems.map(({ label, icon: Icon, screen: target }) => (
            <SidebarItem
              key={label}
              label={label}
              isExpanded={isExpanded}
              isActive={target === screen}
              onClick={() => onNavigate(target)}
              icon={
                <Icon
                  size={17}
                  strokeWidth={1.75}
                  aria-hidden="true"
                  className={cn("shrink-0", target === "dictation" && isDictating && "text-primary")}
                />
              }
              trailing={
                target === "recordings" && recordings.length > 0 ? (
                  <span className="text-2xs text-faint">{recordings.length}</span>
                ) : target === "dictation" && isDictating ? (
                  <span
                    role="img"
                    aria-label="Ditado em andamento"
                    className="size-1.75 animate-record rounded-full bg-primary"
                  />
                ) : undefined
              }
            />
          ))}
        </nav>

        {isExpanded && (
          <>
            <SectionLabel>Dispositivos</SectionLabel>
            <SidebarDevice kind="microphone" source={audioSources.microphone} isLocked={isRecording || isDictating} />
            <SidebarDevice kind="system" source={audioSources.system} isLocked={isRecording} />

            {recordings.length > 0 && <SectionLabel>Recentes</SectionLabel>}
            {recordings.slice(0, RECENT_LIMIT).map((recording) => (
              <SidebarItem
                key={recording.id}
                label={recording.title}
                onClick={() => onOpenRecording(recording.id)}
                className="h-8.5"
                icon={
                  <span
                    data-tone={recordingTone(recording.id)}
                    className="cover-gradient grid size-5 shrink-0 place-items-center rounded-xs text-(--tone-highlight)"
                  >
                    <Waveform
                      levels={recording.waveform.slice(0, THUMBNAIL_BARS)}
                      strokeWidth={2}
                      className="h-2.5 w-3.5"
                    />
                  </span>
                }
              />
            ))}
          </>
        )}
      </div>

      <ModelDownloadIndicator isExpanded={isExpanded} />
      <StorageIndicator isExpanded={isExpanded} />
    </aside>
  );
}
