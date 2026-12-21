import { HardDrive } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import { formatBytes } from "@/lib/format-bytes";
import { useDiskUsage, type DiskUsage } from "@/lib/use-disk-usage";

const UNAVAILABLE = "—";

/** The recordings are part of the used space. The one in progress is not in them until it is saved. */
function describeUsage({ totalBytes, availableBytes }: DiskUsage, recordingsBytes: number) {
  const usedBytes = totalBytes - availableBytes;
  // A disk that compresses files may use less than their size.
  const ownBytes = Math.min(recordingsBytes, usedBytes);
  const percentOf = (bytes: number) => (totalBytes > 0 ? (bytes / totalBytes) * 100 : 0);

  return {
    percent: Math.round(percentOf(usedBytes)),
    recordingsPercent: percentOf(ownBytes),
    othersPercent: percentOf(usedBytes - ownBytes),
    used: formatBytes(usedBytes),
    available: formatBytes(availableBytes),
    total: formatBytes(totalBytes),
  };
}

type LegendRowProps = {
  marker: string;
  label: string;
  value: string;
  /** Part of the row above. */
  isNested?: boolean;
};

function LegendRow({ marker, label, value, isNested = false }: LegendRowProps) {
  return (
    <span className={cn("flex items-center gap-2", isNested && "pl-3.5")}>
      <span className={cn("size-1.5 shrink-0 rounded-2xs", marker)} />
      <span className="min-w-0 flex-1 truncate">{label}</span>
      <span className="whitespace-nowrap text-soft">{value}</span>
    </span>
  );
}

type StorageIndicatorProps = {
  isExpanded: boolean;
  recordingsBytes: number;
  /** Opens the storage settings. */
  onOpen: () => void;
};

export function StorageIndicator({ isExpanded, recordingsBytes, onOpen }: StorageIndicatorProps) {
  const diskUsage = useDiskUsage();
  const usage = diskUsage && describeUsage(diskUsage, recordingsBytes);
  const texts = useI18n().t.sidebar.storage;
  const tooltip = usage ? texts.tooltip(usage.available, usage.total) : texts.unavailable;

  return (
    <button
      type="button"
      title={tooltip}
      aria-label={isExpanded ? undefined : tooltip}
      onClick={onOpen}
      className="flex shrink-0 flex-col gap-2.5 border-t border-line-subtle px-4 pt-3.5 pb-4 text-left text-xs text-muted -outline-offset-2 transition-colors duration-120 hover:bg-surface-hover"
    >
      <span className={cn("flex w-full items-center gap-1.5", !isExpanded && "justify-center")}>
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
      </span>

      {isExpanded && (
        <>
          <span className="flex h-1.5 w-full overflow-hidden rounded-xs bg-line-subtle">
            <span
              className={cn(
                "shrink-0 bg-primary transition-[width] duration-200",
                // Next to a big disk, the recordings would not show.
                usage != null && recordingsBytes > 0 && "min-w-0.75",
              )}
              style={{ width: `${usage?.recordingsPercent ?? 0}%` }}
            />
            <span
              className="bg-primary/35 transition-[width] duration-200"
              style={{ width: `${usage?.othersPercent ?? 0}%` }}
            />
          </span>
          <span className="flex w-full flex-col gap-1.25">
            <LegendRow marker="bg-primary/35" label={texts.used} value={usage?.used ?? UNAVAILABLE} />
            <LegendRow
              isNested
              marker="bg-primary"
              label={texts.recordings}
              value={formatBytes(recordingsBytes)}
            />
            <LegendRow
              marker="border border-line-control-hover"
              label={texts.free}
              value={usage?.available ?? UNAVAILABLE}
            />
          </span>
        </>
      )}
    </button>
  );
}
