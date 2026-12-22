import { invoke } from "@tauri-apps/api/core";
import { Button } from "@/components/ui/Button";
import { useI18n } from "@/i18n/i18n";
import { type ModelStatus, useModelStatus } from "@/lib/use-model-download";

/** The download of the transcription model, which starts by itself with the app. */
export function ModelProgress() {
  const status = useModelStatus();
  return (
    <div className="flex min-h-16 flex-col items-center gap-5 text-center text-base text-muted">
      {status && <ModelProgressContent model={status} />}
    </div>
  );
}

function ModelProgressContent({ model }: { model: ModelStatus }) {
  const { t } = useI18n();
  if (model.status === "ready") return <p>{t.onboarding.description}</p>;
  // It gave up, as when the disk is full.
  if (!("progress" in model)) {
    return (
      <>
        <p className="text-warning">{t.dictation.modelMissing}</p>
        <Button size="xs" onClick={() => void invoke("retry_model_download")}>
          {t.dictation.downloadModel}
        </Button>
      </>
    );
  }

  const percent = Math.floor(model.progress * 100);
  return (
    <>
      <p>{t.onboarding.whileDownloading}</p>
      <div
        role="progressbar"
        aria-label={t.sidebar.model.progress}
        aria-valuenow={percent}
        title={`${percent}%`}
        className="flex h-1 w-40 overflow-hidden rounded-full bg-meter-off"
      >
        <span
          className="bg-primary transition-[width] duration-200"
          style={{ width: `${percent}%` }}
        />
      </div>
      {model.status === "offline" && (
        <p className="text-sm text-warning">{t.sidebar.model.offline}</p>
      )}
    </>
  );
}
