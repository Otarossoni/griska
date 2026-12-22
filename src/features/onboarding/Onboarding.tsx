import { useState } from "react";
import type { AudioSources } from "@/lib/use-audio-sources";
import { DevicesStep } from "./components/DevicesStep";
import { DoneStep } from "./components/DoneStep";
import { WelcomeStep } from "./components/WelcomeStep";

type OnboardingProps = {
  audioSources: AudioSources;
  onFinish: () => void;
  onError: (message: string) => void;
};

/** Shown in a new installation until its end, even if the app closes in the middle. */
export function Onboarding({ audioSources, onFinish, onError }: OnboardingProps) {
  const [step, setStep] = useState<"welcome" | "devices" | "done">("welcome");
  if (step === "welcome") return <WelcomeStep onNext={() => setStep("devices")} />;
  if (step === "done") return <DoneStep onBack={() => setStep("devices")} onNext={onFinish} />;
  return (
    <DevicesStep
      audioSources={audioSources}
      onBack={() => setStep("welcome")}
      onNext={() => setStep("done")}
      onError={onError}
    />
  );
}
