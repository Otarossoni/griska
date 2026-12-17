import { Download } from "lucide-react";
import { cn } from "@/lib/cn";
import { useModelDownload, type ModelDownload } from "@/lib/use-model-download";

const details: Record<ModelDownload["status"], string> = {
  downloading: "Baixando o modelo. Você já pode gravar.",
  paused: "Pausado durante a gravação.",
  offline: "Sem conexão. Tentando de novo em breve.",
};

/** Takes no space once the transcription model is in the computer. */
export function ModelDownloadIndicator({ isExpanded }: { isExpanded: boolean }) {
  const download = useModelDownload();
  if (!download) return null;

  const percent = Math.floor(download.progress * 100);
  const detail = details[download.status];

  return (
    <div
      title={`Transcrição: ${percent}%. ${detail}`}
      className="flex shrink-0 flex-col gap-2.5 border-t border-line-subtle px-4 py-3.5 text-xs text-muted"
    >
      <div className={cn("flex items-center gap-1.5", !isExpanded && "justify-center")}>
        <Download size={16} strokeWidth={1.75} aria-hidden="true" className="shrink-0" />
        {isExpanded && (
          <>
            <span className="flex-1 text-md font-medium text-soft">Transcrição</span>
            <span className="tabular-nums">{percent}%</span>
          </>
        )}
      </div>

      {isExpanded && (
        <>
          <div
            role="progressbar"
            aria-label="Download do modelo de transcrição"
            aria-valuenow={percent}
            className="flex h-1 overflow-hidden rounded-xs bg-line-subtle"
          >
            <span
              className="bg-primary transition-[width] duration-200"
              style={{ width: `${percent}%` }}
            />
          </div>
          <span>{detail}</span>
        </>
      )}
    </div>
  );
}
