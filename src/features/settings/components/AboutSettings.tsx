import { invoke } from "@tauri-apps/api/core";
import { ExternalLink, Info, type LucideIcon, RefreshCw, ShieldCheck } from "lucide-react";
import { useState } from "react";
import { GriskaMark } from "@/components/layout/GriskaMark";
import { Button } from "@/components/ui/Button";
import { useI18n } from "@/i18n/i18n";
import { cn } from "@/lib/cn";
import { version } from "../../../../package.json";
import { SettingRow, SettingsCard } from "./SettingsCard";

/** Pages that Rust knows how to open. Mirrors `Link` in src-tauri/src/commands.rs. */
type Link = "repository" | "releases";

type Update =
  | { status: "unchecked" | "checking" | "up-to-date" }
  | { status: "available"; version: string }
  | { status: "failed"; message: string };

export function AboutSettings({ onError }: { onError: (message: string) => void }) {
  const [update, setUpdate] = useState<Update>({ status: "unchecked" });
  const texts = useI18n().t.settings.about;

  async function check() {
    setUpdate({ status: "checking" });
    try {
      const newer = await invoke<string | null>("check_for_updates");
      setUpdate(newer ? { status: "available", version: newer } : { status: "up-to-date" });
    } catch (error) {
      setUpdate({ status: "failed", message: String(error) });
    }
  }

  const open = (link: Link) =>
    void invoke("open_link", { link }).catch((error: unknown) => onError(String(error)));

  const isChecking = update.status === "checking";

  return (
    <>
      <div className="flex items-center gap-4 rounded-xl border border-line-strong bg-hero p-5">
        <GriskaMark size={40} />
        <div className="flex min-w-0 flex-col gap-0.75">
          <span className="flex flex-wrap items-center gap-x-2 text-3xl font-bold tracking-[-0.02em]">
            Griska <span className="text-hero-title">{version}</span>
            {version.startsWith("0.") && (
              <span className="rounded-xs border border-line-control px-1.5 py-px text-2xs font-medium tracking-normal text-hero-eyebrow">
                {texts.preRelease}
              </span>
            )}
          </span>
          <span className="text-sm text-hero-eyebrow">{texts.tagline}</span>
        </div>
      </div>
      <Notice icon={ShieldCheck} iconClass="text-primary" title={texts.local}>
        {texts.localHelp}
      </Notice>
      <Notice icon={Info} iconClass="text-warning" title={texts.consent}>
        {texts.consentHelp}
      </Notice>
      <SettingsCard>
        <SettingRow
          label={texts.updates}
          help={
            <span role="status">
              {update.status === "available"
                ? texts.available(update.version)
                : update.status === "up-to-date"
                  ? texts.upToDate
                  : update.status === "failed"
                    ? update.message
                    : texts.updatesHelp}
            </span>
          }
        >
          {update.status === "available" ? (
            <Button variant="primary" onClick={() => open("releases")}>
              <ExternalLink size={15} aria-hidden="true" />
              {texts.openDownloads}
            </Button>
          ) : (
            <Button disabled={isChecking} onClick={() => void check()}>
              <RefreshCw size={15} aria-hidden="true" className={cn(isChecking && "animate-spin")} />
              {isChecking ? texts.checking : texts.check}
            </Button>
          )}
        </SettingRow>
        <SettingRow label={texts.source} help={texts.sourceHelp}>
          <Button onClick={() => open("repository")}>
            <ExternalLink size={15} aria-hidden="true" />
            {texts.openRepository}
          </Button>
        </SettingRow>
      </SettingsCard>
    </>
  );
}

type NoticeProps = { icon: LucideIcon; iconClass: string; title: string; children: string };

function Notice({ icon: Icon, iconClass, title, children }: NoticeProps) {
  return (
    <div className="flex gap-3 rounded-xl border border-line bg-surface-translucent px-4.5 py-4">
      <Icon
        size={18}
        strokeWidth={1.75}
        aria-hidden="true"
        className={cn("mt-px shrink-0", iconClass)}
      />
      <div className="flex flex-col gap-1">
        <span className="text-base font-semibold">{title}</span>
        <span className="text-sm leading-[1.55] text-muted">{children}</span>
      </div>
    </div>
  );
}
