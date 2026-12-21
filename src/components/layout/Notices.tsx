import * as Toast from "@radix-ui/react-toast";
import { CircleCheck, TriangleAlert, X } from "lucide-react";
import { useI18n } from "@/i18n/i18n";
import { SUCCESS_MS, type Notice } from "@/lib/notices";

type NoticesProps = {
  notices: Notice[];
  onDismiss: (id: number) => void;
};

/** Messages for the user, in the corner of the window. A success goes by itself. */
export function Notices({ notices, onDismiss }: NoticesProps) {
  const { t } = useI18n();
  return (
    <Toast.Provider swipeDirection="right" label={t.window.notices}>
      {notices.map(({ id, kind, message }) => {
        const isSuccess = kind === "success";
        const Icon = isSuccess ? CircleCheck : TriangleAlert;
        return (
          <Toast.Root
            key={id}
            duration={isSuccess ? SUCCESS_MS : Infinity}
            type={isSuccess ? "background" : "foreground"}
            onOpenChange={(isOpen) => isOpen || onDismiss(id)}
            className="flex items-start gap-2.5 rounded-lg border border-line bg-surface px-3 py-2.5 shadow-menu motion-safe:animate-notice data-[swipe=move]:translate-x-(--radix-toast-swipe-move-x)"
          >
            <Icon
              size={16}
              strokeWidth={2}
              aria-hidden="true"
              className={isSuccess ? "mt-px shrink-0 text-primary" : "mt-px shrink-0 text-warning"}
            />
            <Toast.Description className="min-w-0 flex-1 text-sm leading-snug break-words text-soft">
              {message}
            </Toast.Description>
            <Toast.Close
              aria-label={t.window.dismissNotice}
              className="-m-1 grid size-6 shrink-0 place-items-center rounded-sm text-muted transition-colors duration-120 hover:bg-surface-active hover:text-foreground"
            >
              <X size={14} strokeWidth={2} aria-hidden="true" />
            </Toast.Close>
          </Toast.Root>
        );
      })}
      {/* F8, the default of Radix, may be a shortcut of the user, and would take the focus. */}
      <Toast.Viewport
        hotkey={[]}
        label={t.window.notices}
        className="fixed right-4 bottom-4 z-50 flex w-90 max-w-[calc(100vw-2rem)] flex-col gap-2 outline-none" />
    </Toast.Provider>
  );
}
