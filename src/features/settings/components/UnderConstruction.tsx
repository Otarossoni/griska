import { Construction } from "lucide-react";
import { useI18n } from "@/i18n/i18n";

/** Stands in for a category whose settings are not built yet. */
export function UnderConstruction() {
  const { t } = useI18n();
  return (
    <div className="flex flex-col items-center gap-2.5 rounded-xl border border-dashed border-line-control px-6 py-11 text-center">
      <Construction size={22} strokeWidth={1.8} className="text-warning" aria-hidden="true" />
      <span className="text-lg font-semibold">{t.settings.underConstruction}</span>
      <span className="max-w-90 text-md leading-[1.5] text-muted">
        {t.settings.underConstructionHelp}
      </span>
    </div>
  );
}
