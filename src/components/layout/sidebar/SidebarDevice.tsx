import { DeviceIcon } from "@/components/ui/DeviceIcon";
import { DeviceMenu } from "@/components/ui/DeviceMenu";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import type { AudioSource, AudioSources } from "@/lib/use-audio-sources";

type SidebarDeviceProps = {
  kind: keyof AudioSources;
  source: AudioSource;
  isLocked: boolean;
};

/** Device in use. Clicking it opens the menu to choose another one. */
export function SidebarDevice({ kind, source, isLocked }: SidebarDeviceProps) {
  const { selected, isLoading, isOff } = source;
  const { t } = useI18n();
  const name = isOff
    ? t.common.off
    : (selected?.name ?? (isLoading ? t.common.searching : t.sidebar.noDevice));
  const canChange = selected !== undefined && !isLocked && !isOff;

  return (
    <DeviceMenu source={source} isLocked={isLocked || isOff} side="right" align="start">
      <button
        type="button"
        title={
          isOff ? t.common.offInSettings : canChange ? t.sidebar.clickToChange(name) : name
        }
        className="flex h-12 w-full shrink-0 items-center gap-3 rounded-md px-2.5 text-left text-nav -outline-offset-2 transition-colors duration-120 enabled:hover:bg-surface-hover enabled:hover:text-foreground data-[state=open]:bg-surface-hover"
      >
        <DeviceIcon kind={kind} />
        <span className="flex min-w-0 flex-1 flex-col gap-0.5">
          <span className="text-xs text-subtle">{t.audioSources[kind].direction}</span>
          <span className="truncate">{name}</span>
        </span>
        <span
          className={cn(
            "size-1.5 shrink-0 rounded-full",
            selected && !isOff ? "bg-primary" : "bg-line-control-hover",
          )}
        />
      </button>
    </DeviceMenu>
  );
}
