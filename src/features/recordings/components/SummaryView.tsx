import { LoaderCircle, RefreshCw, Sparkles } from "lucide-react";
import { type ReactNode, useState } from "react";
import { Button } from "@/components/ui/Button";
import { ConfirmDialog } from "@/components/ui/ConfirmDialog";
import { ExportMenu, type TextFormat } from "@/components/ui/ExportMenu";
import { ObsidianButton, SendAgainItem } from "@/components/ui/ObsidianButton";
import { useI18n } from "@/i18n/i18n";
import type { ObsidianNote } from "@/lib/use-obsidian-note";
import { type Provider, providerNames, type Summary, type useSummary } from "@/lib/use-summary";

type SummaryViewProps = {
  summary: ReturnType<typeof useSummary>;
  /** `null` when no one is connected. */
  provider: Provider | null;
  /** Whether the transcript has anything to summarize. */
  hasSpeech: boolean;
  isExporting: boolean;
  onExport: (format: TextFormat) => void;
  /** `undefined` when it is not connected. */
  obsidian?: ObsidianNote;
  onOpenIntegrations: () => void;
};

/** The summary of a recording, or what is needed to have one. */
export function SummaryView({
  summary: { summary, isBusy, error, start, cancel },
  provider,
  hasSpeech,
  isExporting,
  onExport,
  obsidian,
  onOpenIntegrations,
}: SummaryViewProps) {
  const { t } = useI18n();
  const texts = t.recording.summary;
  const [isAsking, setIsAsking] = useState(false);

  if (summary === undefined) return null;
  if (!summary && !hasSpeech) {
    return <p className="py-6 text-md text-muted">{t.recording.transcript.empty}</p>;
  }

  return (
    <div className="flex flex-col gap-4 pt-3.5">
      {isBusy && (
        <div role="status" className="flex items-center gap-2.5 text-md text-muted">
          <LoaderCircle size={16} strokeWidth={2.2} aria-hidden="true" className="animate-spin" />
          {texts.waiting}
          <Button size="sm" onClick={cancel}>
            {t.common.cancel}
          </Button>
        </div>
      )}
      {!isBusy && error && provider && (
        <div role="alert" className="flex flex-wrap items-center gap-3 text-md text-warning">
          {error.message}
          {error.needsModel && (
            <Button size="sm" className="text-foreground" onClick={onOpenIntegrations}>
              {texts.chooseModel}
            </Button>
          )}
          {/* Also then, because the model may already be another. */}
          <Button size="sm" className="text-foreground" onClick={start}>
            {texts.retry}
          </Button>
        </div>
      )}
      {summary ? (
        <SummaryCard summary={summary}>
          {provider && !isBusy && (
            <Button size="sm" onClick={() => setIsAsking(true)}>
              <RefreshCw size={14} strokeWidth={1.75} aria-hidden="true" />
              {texts.again}
            </Button>
          )}
          {obsidian && <ObsidianButton note={obsidian} />}
          <ExportMenu isExporting={isExporting} onExport={onExport}>
            {obsidian && <SendAgainItem note={obsidian} />}
          </ExportMenu>
        </SummaryCard>
      ) : !provider ? (
        <Invitation title={texts.connectTitle} help={texts.connectHelp}>
          <Button variant="primary" onClick={onOpenIntegrations}>
            {texts.connect}
          </Button>
        </Invitation>
      ) : (
        !isBusy &&
        !error && (
          <Invitation title={texts.empty} help={texts.sends(providerNames[provider])}>
            <Button variant="primary" onClick={start}>
              {texts.start}
            </Button>
          </Invitation>
        )
      )}
      <ConfirmDialog
        isOpen={isAsking}
        onOpenChange={setIsAsking}
        title={texts.confirmTitle}
        description={texts.confirmHelp}
        cancelLabel={t.common.cancel}
        confirmLabel={texts.again}
        confirmVariant="primary"
        onConfirm={start}
      />
    </div>
  );
}

function Invitation({
  title,
  help,
  children,
}: {
  title: string;
  help: string;
  children: ReactNode;
}) {
  return (
    <div className="flex flex-col items-center gap-3 rounded-xl border border-line bg-surface-translucent px-5 py-9 text-center">
      <Sparkles size={22} strokeWidth={1.6} aria-hidden="true" className="text-primary" />
      <div className="flex flex-col gap-1">
        <h3 className="text-lg font-semibold">{title}</h3>
        <p className="text-md text-muted">{help}</p>
      </div>
      {children}
    </div>
  );
}

/** `children` are the actions. */
function SummaryCard({ summary, children }: { summary: Summary; children: ReactNode }) {
  const texts = useI18n().t.recording.summary;

  return (
    <article className="@container overflow-hidden rounded-xl border border-line bg-surface-translucent">
      <header className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2.5 border-b border-line px-5 py-3">
        <p className="flex items-center gap-2 text-sm text-muted">
          <Sparkles
            size={16}
            strokeWidth={1.75}
            aria-hidden="true"
            className="shrink-0 text-primary"
          />
          {texts.madeBy(summary.model)}
        </p>
        <div className="flex flex-wrap gap-2">{children}</div>
      </header>
      <div className="flex flex-col gap-6 px-5 py-5 text-base leading-[1.65] text-soft select-text">
        <p className="max-w-230 text-xl leading-[1.6] text-foreground">{summary.overview}</p>
        {/* The same title may come twice. */}
        {summary.sections.map(({ title, paragraphs, bullets }, index) => (
          <section
            key={index}
            className="grid gap-x-8 gap-y-2.5 border-t border-line pt-5 @3xl:grid-cols-[180px_1fr]"
          >
            <h3 className="text-lg leading-[1.6] font-semibold text-foreground">{title}</h3>
            <div className="flex max-w-180 flex-col gap-2.5">
              {paragraphs.map((paragraph, at) => (
                <p key={at}>{paragraph}</p>
              ))}
              {bullets.length > 0 && (
                <ul className="flex list-disc flex-col gap-2 pl-5 marker:text-primary">
                  {bullets.map((bullet, at) => (
                    <li key={at} className="pl-1">
                      {bullet}
                    </li>
                  ))}
                </ul>
              )}
            </div>
          </section>
        ))}
      </div>
    </article>
  );
}
