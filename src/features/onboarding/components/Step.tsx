import { ChevronLeft } from "lucide-react";
import { type ReactNode, useEffect, useRef } from "react";
import { Button } from "@/components/ui/Button";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";

const STEPS = [1, 2, 3];

type StepProps = {
  number: number;
  /** Above the title. */
  image?: ReactNode;
  title: string;
  children?: ReactNode;
  onBack?: () => void;
  /** Of the only other button. */
  nextLabel: string;
  onNext: () => void;
};

/** Fills the small window of the welcome, whose size is in src-tauri/src/onboarding.rs. */
export function Step({ number, image, title, children, onBack, nextLabel, onNext }: StepProps) {
  const texts = useI18n().t.onboarding;
  const heading = useRef<HTMLHeadingElement>(null);
  // The button that had the focus is gone. Screen readers also read the new title.
  useEffect(() => heading.current?.focus(), []);

  return (
    <main className="flex min-h-0 flex-1 animate-screen flex-col gap-6 px-8 pt-2 pb-6">
      <div className="scroll-area flex min-h-0 flex-1 flex-col">
        <div className="my-auto flex flex-col gap-8">
          <div className="flex flex-col items-center gap-8 text-center">
            {image}
            <h2
              ref={heading}
              tabIndex={-1}
              className="text-2xl font-bold tracking-[-0.02em] outline-none"
            >
              {title}
            </h2>
          </div>
          {children}
        </div>
      </div>
      <div className="flex gap-2">
        {onBack && (
          <Button variant="ghost" size="iconLg" aria-label={texts.back} title={texts.back} onClick={onBack}>
            <ChevronLeft size={18} strokeWidth={1.75} aria-hidden="true" />
          </Button>
        )}
        <Button variant="primary" size="lg" onClick={onNext} className="flex-1 justify-center">
          {nextLabel}
        </Button>
      </div>
      <div
        role="img"
        aria-label={texts.step(number, STEPS.length)}
        className="flex justify-center gap-1.5"
      >
        {STEPS.map((step) => (
          <span
            key={step}
            className={cn("size-1.5 rounded-full", step === number ? "bg-primary" : "bg-meter-off")}
          />
        ))}
      </div>
    </main>
  );
}
