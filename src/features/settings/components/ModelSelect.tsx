import { Select } from "@/components/ui/Select";
import { useI18n } from "@/i18n/i18n";
import { formatDayInput } from "@/lib/day";
import type { ProviderModel } from "@/lib/use-summary";

type ModelSelectProps = {
  /** `undefined` until the user chooses. */
  value: string | undefined;
  models: ProviderModel[];
  onChange: (model: string) => void;
  disabled?: boolean;
  onOpenChange?: (isOpen: boolean) => void;
};

/** The models that the account can use, and until when. */
export function ModelSelect({ models, ...props }: ModelSelectProps) {
  const texts = useI18n().t.settings.summaries;
  const options = models.map(({ id, shutdownDate }) => ({
    value: id,
    label: shutdownDate ? `${id} (${texts.leaves(formatDayInput(shutdownDate))})` : id,
  }));
  return <Select label={texts.model} options={options} {...props} />;
}
