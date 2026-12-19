import { type ReactNode, useId } from "react";
import { useI18n } from "@/i18n/i18n";

type SettingsGroupProps = {
  title: string;
  /** A `SettingsCard`. */
  children: ReactNode;
};

/** Names a card, on screens with more than one subject. */
export function SettingsGroup({ title, children }: SettingsGroupProps) {
  const id = useId();
  return (
    <section aria-labelledby={id} className="flex flex-col gap-2 not-first:mt-2">
      <h3 id={id} className="text-md font-semibold text-soft">
        {title}
      </h3>
      {children}
    </section>
  );
}

/** Rows of settings, one below the other. */
export function SettingsCard({ children }: { children: ReactNode }) {
  return (
    <div className="flex flex-col divide-y divide-line-subtle rounded-xl border border-line bg-surface-translucent px-4.5">
      {children}
    </div>
  );
}

type SettingRowProps = {
  label: string;
  /** A small control next to the label. */
  labelAction?: ReactNode;
  help?: ReactNode;
  /** The setting is shown but does nothing yet. */
  isComingSoon?: boolean;
  /** The control, on the right. */
  children: ReactNode;
};

export function SettingRow({
  label,
  labelAction,
  help,
  isComingSoon = false,
  children,
}: SettingRowProps) {
  const { t } = useI18n();
  return (
    <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-3 py-3.75">
      <div className="flex min-w-0 flex-1 basis-45 flex-col gap-0.75">
        <span className="flex items-center gap-2 text-base font-semibold">
          {label}
          {labelAction}
          {isComingSoon && (
            <span className="rounded-xs border border-line-control px-1.5 py-px text-2xs font-medium text-subtle">
              {t.common.comingSoon}
            </span>
          )}
        </span>
        {help && <span className="text-sm leading-[1.45] text-muted empty:hidden">{help}</span>}
      </div>
      {children}
    </div>
  );
}
