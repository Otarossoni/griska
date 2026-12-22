import * as DropdownMenu from "@radix-ui/react-dropdown-menu";
import { Check } from "lucide-react";
import type { ReactElement } from "react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import type { AudioSource } from "@/lib/use-audio-sources";

const DEFAULT = "default";

type DeviceMenuItemProps = {
  value: string;
  label: string;
  className: string;
};

function DeviceMenuItem({ value, label, className }: DeviceMenuItemProps) {
  return (
    <DropdownMenu.RadioItem
      value={value}
      title={label}
      className={cn(
        "flex h-8.5 shrink-0 items-center gap-2.5 rounded-sm px-2.5 text-md outline-none",
        className,
      )}
    >
      <span className="min-w-0 flex-1 truncate">{label}</span>
      <span className="size-3.5 shrink-0 text-primary">
        <DropdownMenu.ItemIndicator>
          <Check size={14} strokeWidth={2.2} aria-hidden="true" />
        </DropdownMenu.ItemIndicator>
      </span>
    </DropdownMenu.RadioItem>
  );
}

type DeviceMenuProps = {
  source: AudioSource;
  /** Where the menu opens, relative to the trigger. */
  side?: "bottom" | "right";
  align?: "start" | "end";
  /** While recording, the devices in use cannot change. */
  isLocked?: boolean;
  /** As wide as the trigger, for one that is a field. */
  fitsTrigger?: boolean;
  /** A single button, which must forward its props. */
  children: ReactElement;
};

/** Menu to choose the device of an audio source. Disabled when there is none. */
export function DeviceMenu({
  source,
  side = "bottom",
  align = "end",
  isLocked = false,
  fitsTrigger = false,
  children,
}: DeviceMenuProps) {
  const { t } = useI18n();
  return (
    <DropdownMenu.Root modal={false}>
      <DropdownMenu.Trigger asChild disabled={isLocked || source.devices.length === 0}>
        {children}
      </DropdownMenu.Trigger>
      <DropdownMenu.Portal>
        <DropdownMenu.Content
          side={side}
          align={align}
          sideOffset={6}
          collisionPadding={12}
          className={cn(
            "z-40 flex max-h-(--radix-dropdown-menu-content-available-height) flex-col rounded-lg border border-line-strong bg-menu p-1.25 shadow-menu",
            fitsTrigger ? "w-(--radix-dropdown-menu-trigger-width)" : "w-96",
          )}
        >
          <DropdownMenu.RadioGroup
            value={source.isFollowingDefault ? DEFAULT : source.selected?.id}
            onValueChange={(value) =>
              value === DEFAULT ? source.followDefault() : source.select(value)
            }
            className="flex min-h-0 flex-col gap-1.25"
          >
            {source.defaultDevice && (
              <DeviceMenuItem
                value={DEFAULT}
                label={
                  source.isSystemDefault
                    ? t.sidebar.systemDefault(source.defaultDevice.name)
                    : t.sidebar.appDefault(source.defaultDevice.name)
                }
                className="bg-surface-active text-foreground data-highlighted:bg-line-control"
              />
            )}
            {/* Only the devices scroll, so the default stays in view. */}
            <div className="min-h-0 overflow-y-auto">
              {source.devices.map((device) => (
                <DeviceMenuItem
                  key={device.id}
                  value={device.id}
                  label={device.name}
                  className="text-soft data-highlighted:bg-surface-hover data-highlighted:text-foreground"
                />
              ))}
            </div>
          </DropdownMenu.RadioGroup>
        </DropdownMenu.Content>
      </DropdownMenu.Portal>
    </DropdownMenu.Root>
  );
}
