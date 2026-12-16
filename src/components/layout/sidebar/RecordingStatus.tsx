import { Mic } from "lucide-react";
import { cn } from "@/lib/cn";
import type { Readiness } from "@/lib/describe-readiness";

type RecordingStatusProps = {
  isExpanded: boolean;
  readiness: Readiness;
};

export function RecordingStatus({ isExpanded, readiness }: RecordingStatusProps) {
  return (
    <div
      title={readiness.title}
      className={cn(
        "flex h-16 shrink-0 items-center gap-2.5 border-b border-line-subtle px-4",
        !isExpanded && "justify-center",
      )}
    >
      <span
        className={cn(
          "grid size-8 shrink-0 place-items-center rounded-full border border-line-strong bg-surface-hover",
          readiness.isComplete ? "text-primary" : "text-warning",
        )}
      >
        <Mic size={15} strokeWidth={1.9} aria-hidden="true" />
      </span>
      {isExpanded && (
        <div className="flex min-w-0 flex-1 flex-col gap-0.5">
          <span className="truncate text-lg font-semibold">{readiness.title}</span>
          <span className="truncate text-xs text-muted">{readiness.detail}</span>
        </div>
      )}
    </div>
  );
}
