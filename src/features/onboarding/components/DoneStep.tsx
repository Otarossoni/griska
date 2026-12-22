import { Check } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { Step } from "./Step";

export function DoneStep({ onBack, onNext }: { onBack: () => void; onNext: () => void }) {
  const texts = useI18n().t.onboarding;
  return (
    <Step
      number={3}
      image={
        <Check size={72} strokeWidth={1.75} aria-hidden="true" className="text-primary" />
      }
      title={texts.done}
      onBack={onBack}
      nextLabel={texts.start}
      onNext={onNext}
    />
  );
}
