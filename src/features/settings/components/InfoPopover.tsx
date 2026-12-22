import * as Popover from "@radix-ui/react-popover";
import { Info } from "lucide-react";
import type { ReactNode } from "react";

/** An explanation that is only needed now and then, next to the label of a setting. */
export function InfoPopover({ label, children }: { label: string; children: ReactNode }) {
  return (
    <Popover.Root>
      <Popover.Trigger
        aria-label={label}
        title={label}
        className="-m-1 rounded-sm p-1 text-muted transition-colors duration-120 hover:text-foreground"
      >
        <Info size={14} strokeWidth={1.9} aria-hidden="true" />
      </Popover.Trigger>
      <Popover.Portal>
        <Popover.Content
          align="start"
          sideOffset={6}
          collisionPadding={12}
          aria-label={label}
          className="z-40 flex w-88 flex-col gap-3 rounded-lg border border-line-strong bg-menu px-3.5 py-3 text-sm leading-[1.5] text-muted shadow-menu outline-none"
        >
          {children}
        </Popover.Content>
      </Popover.Portal>
    </Popover.Root>
  );
}
