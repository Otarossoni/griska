import { X } from "lucide-react";
import { useI18n } from "@/i18n/i18n";

type NoticeBarProps = {
  message: string | undefined;
  onDismiss: () => void;
};

/** Last message for the user. Always mounted, so that screen readers announce changes. */
export function NoticeBar({ message, onDismiss }: NoticeBarProps) {
  const { t } = useI18n();
  return (
    <div role="status">
      {message && (
        <div className="flex items-center gap-3 border-b border-line-subtle bg-surface px-5.5 py-2.5 text-md text-warning">
          <span className="flex-1">{message}</span>
          <button
            type="button"
            aria-label={t.window.dismissNotice}
            onClick={onDismiss}
            className="text-muted hover:text-foreground"
          >
            <X size={14} strokeWidth={2} aria-hidden="true" />
          </button>
        </div>
      )}
    </div>
  );
}
