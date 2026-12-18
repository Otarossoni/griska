import { HardDrive } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import { formatBytes } from "@/lib/format-bytes";
import { useDiskUsage, type DiskUsage } from "@/lib/use-disk-usage";

const UNAVAILABLE = "—";

function describeUsage({ totalBytes, availableBytes }: DiskUsage) {
  const usedBytes = totalBytes - availableBytes;

  return {
    percent: totalBytes > 0 ? Math.round((usedBytes / totalBytes) * 100) : 0,
    used: formatBytes(usedBytes),
    available: formatBytes(availableBytes),
    total: formatBytes(totalBytes),
  };
}

function LegendRow({ marker, label, value }: { marker: string; label: string; value: string }) {
  return (
    <div className="flex items-center gap-2">
      <span className={cn("size-1.5 shrink-0 rounded-2xs", marker)} />
      <span className="flex-1">{label}</span>
      <span className="text-soft">{value}</span>
    </div>
  );
}

export function StorageIndicator({ isExpanded }: { isExpanded: boolean }) {
  const diskUsage = useDiskUsage();
  const usage = diskUsage && describeUsage(diskUsage);
  const texts = useI18n().t.sidebar.storage;

  return (
    <div
      title={usage ? texts.tooltip(usage.available, usage.total) : texts.unavailable}
      className="flex shrink-0 flex-col gap-2.5 border-t border-line-subtle px-4 pt-3.5 pb-4 text-xs text-muted"
    >
      <div className={cn("flex items-center gap-1.5", !isExpanded && "justify-center")}>
        <HardDrive size={16} strokeWidth={1.75} aria-hidden="true" className="shrink-0" />
        {isExpanded && (
          <>
            <span className="flex-1 text-md font-medium text-soft">{texts.title}</span>
            {usage && (
              <span className="whitespace-nowrap">
                {usage.percent}%
                <span className="hidden @min-[216px]:inline">{texts.usedSuffix}</span>
              </span>
            )}
          </>
        )}
      </div>

      {isExpanded && (
        <>
          <div className="flex h-1 overflow-hidden rounded-xs bg-line-subtle">
            <span
              className="bg-primary transition-[width] duration-200"
              style={{ width: `${usage?.percent ?? 0}%` }}
            />
          </div>
          <div className="flex flex-col gap-1.25">
            <LegendRow marker="bg-primary" label={texts.used} value={usage?.used ?? UNAVAILABLE} />
            <LegendRow
              marker="border border-line-control-hover"
              label={texts.free}
              value={usage?.available ?? UNAVAILABLE}
            />
          </div>
        </>
      )}
    </div>
  );
}
