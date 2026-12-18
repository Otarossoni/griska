import { Button } from "@/components/ui/Button";
import { RecordingCard } from "@/components/ui/RecordingCard";
import { useI18n } from "@/i18n/i18n";
import { describeReadiness } from "@/lib/describe-readiness";
import type { Recording } from "@/lib/recording";
import type { AudioSources } from "@/lib/use-audio-sources";
import type { Recorder } from "@/lib/use-recorder";
import { Hero } from "./components/Hero";

const RECENT_LIMIT = 5;

type HomeProps = {
  audioSources: AudioSources;
  recorder: Recorder;
  isDictating: boolean;
  recordings: Recording[];
  onShowAllRecordings: () => void;
  onOpenRecording: (id: string) => void;
};

export function Home({
  audioSources,
  recorder,
  isDictating,
  recordings,
  onShowAllRecordings,
  onOpenRecording,
}: HomeProps) {
  const hasRecordings = recordings.length > 0;
  const { t } = useI18n();

  return (
    <div className="mx-auto flex max-w-content animate-screen flex-col gap-4 px-5.5 pt-5 pb-7">
      <Hero
        headline={describeReadiness(audioSources).headline}
        audioSources={audioSources}
        recorder={recorder}
        isDictating={isDictating}
      />

      <section aria-labelledby="recent-recordings" className="mt-3 flex flex-col gap-4">
        <div className="flex items-baseline justify-between">
          <h2 id="recent-recordings" className="text-2xl font-bold tracking-[-0.01em]">
            {t.home.recent}
          </h2>
          {hasRecordings && (
            <Button variant="ghost" size="xs" onClick={onShowAllRecordings}>
              {t.home.seeAll}
            </Button>
          )}
        </div>
        {hasRecordings ? (
          <ul className="grid grid-cols-5 gap-3">
            {recordings.slice(0, RECENT_LIMIT).map((recording) => (
              <li key={recording.id}>
                <RecordingCard recording={recording} onOpen={onOpenRecording} />
              </li>
            ))}
          </ul>
        ) : (
          <p className="rounded-xl border border-dashed border-line-strong p-7 text-center text-md text-muted">
            {t.home.empty}
          </p>
        )}
      </section>
    </div>
  );
}
