import { GriskaMark } from "@/components/layout/GriskaMark";
import { useI18n } from "@/i18n/i18n";
import { ModelProgress } from "./ModelProgress";
import { Step } from "./Step";

/** Never waits for the download, which goes on after the welcome. */
export function WelcomeStep({ onNext }: { onNext: () => void }) {
  const texts = useI18n().t.onboarding;
  return (
    <Step
      number={1}
      image={<GriskaMark size={72} />}
      title={texts.welcome}
      nextLabel={texts.continue}
      onNext={onNext}
    >
      <ModelProgress />
    </Step>
  );
}
