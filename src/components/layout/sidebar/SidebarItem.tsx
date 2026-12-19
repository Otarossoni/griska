import type { ReactNode } from "react";
import { cn } from "@/lib/cn";

type SidebarItemProps = {
  label: string;
  icon: ReactNode;
  trailing?: ReactNode;
  isActive?: boolean;
  /** Without it, the item is visual only. */
  onClick?: () => void;
  isExpanded?: boolean;
  className?: string;
};

export function SidebarItem({
  label,
  icon,
  trailing,
  isActive = false,
  onClick,
  isExpanded = true,
  className = "h-9",
}: SidebarItemProps) {
  return (
    <button
      type="button"
      title={label}
      aria-label={label}
      aria-current={isActive ? "page" : undefined}
      aria-disabled={onClick ? undefined : true}
      onClick={onClick}
      className={cn(
        "flex w-full shrink-0 items-center gap-3 rounded-md text-left -outline-offset-2 transition-colors duration-120",
        isExpanded ? "px-2.5" : "justify-center",
        isActive
          ? "bg-surface-active font-semibold"
          : "text-nav hover:bg-surface-hover hover:text-foreground",
        className,
      )}
    >
      {icon}
      {isExpanded && (
        <>
          <span className="min-w-0 flex-1 truncate">{label}</span>
          {trailing}
        </>
      )}
    </button>
  );
}
