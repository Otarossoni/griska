import type { LucideIcon } from "lucide-react";
import { type ReactNode, useId } from "react";

type IntegrationSectionProps = {
  icon: LucideIcon;
  /** Tells it apart from the other ones. See the tones in tokens.css. */
  tone: "violet" | "blue";
  title: string;
  help: string;
  /** What to call the state, once connected. */
  connected: string | undefined;
  /** Connects or disconnects. */
  action: ReactNode;
  /** Its `IntegrationGroup`s, once connected. */
  children: ReactNode;
};

/** One of the integrations, in a block of its own color. */
export function IntegrationSection({
  icon: Icon,
  tone,
  title,
  help,
  connected,
  action,
  children,
}: IntegrationSectionProps) {
  const id = useId();
  return (
    <section
      aria-labelledby={id}
      data-tone={tone}
      className="mt-1.5 overflow-hidden rounded-xl border border-(--tone-highlight)/30 bg-surface-translucent not-first-of-type:mt-5"
    >
      <div className="flex items-center gap-4 bg-(--tone-highlight)/10 px-4.5 py-4.5">
        <span className="cover-gradient grid size-11 shrink-0 place-items-center rounded-xl border border-(--tone-highlight)/30 text-(--tone-highlight)">
          <Icon size={21} strokeWidth={1.6} aria-hidden="true" />
        </span>
        <div className="flex min-w-0 flex-1 flex-col gap-0.75">
          <span className="flex flex-wrap items-center gap-x-2.5 gap-y-1">
            <h3 id={id} className="text-2xl font-semibold tracking-[-0.02em]">
              {title}
            </h3>
            {connected && (
              <span className="flex items-center gap-1.5 rounded-full bg-primary/12 px-2 py-0.5 text-2xs font-medium text-primary">
                <span className="size-1.5 rounded-full bg-primary" />
                {connected}
              </span>
            )}
          </span>
          <span className="text-sm leading-[1.45] text-muted">{help}</span>
        </div>
        {action}
      </div>
      {children}
    </section>
  );
}

type IntegrationGroupProps = {
  title: string;
  /** Rows of settings. */
  children: ReactNode;
};

/** Settings of an integration that are about the same subject. */
export function IntegrationGroup({ title, children }: IntegrationGroupProps) {
  const id = useId();
  return (
    <section aria-labelledby={id} className="border-t border-line-strong px-4.5 pt-4 pb-1">
      <h4 id={id} className="text-md font-semibold text-(--tone-highlight)">
        {title}
      </h4>
      <div className="flex flex-col divide-y divide-line-subtle">{children}</div>
    </section>
  );
}
