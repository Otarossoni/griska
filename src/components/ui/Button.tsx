import type { ComponentProps } from "react";
import { cn } from "@/lib/cn";

const variants = {
  primary: "bg-primary font-semibold text-primary-foreground hover:bg-primary-hover",
  outline:
    "border border-line-control font-medium hover:border-line-control-hover hover:bg-surface-hover",
  danger: "bg-danger font-semibold text-white hover:bg-danger/85",
  ghost: "text-muted hover:bg-surface-hover hover:text-foreground",
};

const sizes = {
  xs: "rounded-sm px-2 py-1 text-sm",
  sm: "h-8 rounded-md px-3 text-sm",
  md: "h-9 rounded-lg px-3.5 text-md",
  icon: "size-9 justify-center rounded-lg",
  lg: "h-9.5 rounded-lg px-3.5 text-base",
  /** As high as `lg`. */
  iconLg: "size-9.5 justify-center rounded-lg",
  pill: "h-11 rounded-full px-4.5 text-base",
};

type ButtonProps = ComponentProps<"button"> & {
  variant?: keyof typeof variants;
  size?: keyof typeof sizes;
};

export function Button({
  variant = "outline",
  size = "md",
  className,
  ...props
}: ButtonProps) {
  return (
    <button
      type="button"
      className={cn(
        "flex shrink-0 items-center gap-2 whitespace-nowrap transition-colors duration-120 disabled:pointer-events-none disabled:opacity-50",
        variants[variant],
        sizes[size],
        className,
      )}
      {...props}
    />
  );
}
