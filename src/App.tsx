import { invoke, isTauri } from "@tauri-apps/api/core";
import { useCallback, useEffect, useState } from "react";
import { AppShell } from "@/components/layout/AppShell";
import { WindowFrame } from "@/components/layout/WindowFrame";
import { TextMenu } from "@/components/ui/TextMenu";
import { Dictation } from "@/features/dictation/Dictation";
import { Home } from "@/features/home/Home";
import { Onboarding } from "@/features/onboarding/Onboarding";
import { RecordingDetail } from "@/features/recordings/RecordingDetail";
import { Recordings } from "@/features/recordings/Recordings";
import { useLibrary } from "@/features/recordings/use-library";
import { Settings, type Category } from "@/features/settings/Settings";
import { useI18n } from "@/i18n/i18n";
import { useClock } from "@/lib/clock";
import { addNotice, type Notice, type Notify } from "@/lib/notices";
import type { Screen } from "@/lib/screens";
import { useAudioSources } from "@/lib/use-audio-sources";
import { useDictation } from "@/lib/use-dictation";
import { useRecorder } from "@/lib/use-recorder";
import { useRecordings } from "@/lib/use-recordings";
import { useSettings } from "@/lib/use-settings";
import { useTauriEvent } from "@/lib/use-tauri-event";

export function App() {
  // Everything renders again in another language or clock, including the texts made outside components.
  const { t, language } = useI18n();
  useClock();
  const [screen, setScreen] = useState<Screen>("home");
  const [settingsCategory, setSettingsCategory] = useState<Category>("general");
  const [notices, setNotices] = useState<Notice[]>([]);
  const notify: Notify = useCallback(
    (message, kind = "problem") => setNotices((notices) => addNotice(notices, message, kind)),
    [],
  );
  const { settings, save } = useSettings(notify);
  const { inUse: audioSources, defaults: defaultSources } = useAudioSources(settings, save);
  useTauriEvent("notice", notify);
  // From here, because a notice sent while the app starts could come before anyone listens.
  useEffect(() => {
    if (!isTauri()) return;
    invoke<string | null>("send_pending_notes").then(
      (failure) => failure && notify(failure),
      console.error,
    );
  }, []);
  // A notice on the screen stays in the language it came in. It goes away instead.
  useEffect(() => setNotices([]), [language]);
  /** Also out of this window, which may be hidden. */
  function report(message: string) {
    notify(message);
    if (isTauri()) void invoke("show_failure", { message });
  }
  const ownRecorder = useRecorder(
    audioSources,
    settings?.confirmStop ?? false,
    report,
    ({ id, title, wasStoppedHere }) => {
      notify(title ? t.home.saved(title) : t.home.savedUntitled, "success");
      // Stopped from elsewhere, the window stays as it is: the user may be reading something in it.
      if (wasStoppedHere) setOpenId(id);
    },
  );
  /** A recording is followed on the home, from whatever screen it was started. */
  const recorder = {
    ...ownRecorder,
    start: () => {
      navigate("home");
      ownRecorder.start();
    },
  };
  // From the tray or the pill. With the window in sight, the user may be reading something in it.
  useTauriEvent<boolean>("new-recording-requested", (isOutOfSight) => {
    if (isOutOfSight) navigate("home");
    ownRecorder.start();
  });
  const dictation = useDictation(audioSources.microphone, report);
  useTauriEvent<boolean>("new-dictation-requested", (isOutOfSight) => {
    if (isOutOfSight) navigate("dictation");
    if (audioSources.microphone.selected) dictation.start();
    else report(t.dictation.noMicrophone);
  });
  useTauriEvent("open-dictation-requested", () => navigate("dictation"));
  useTauriEvent("open-settings-requested", () => navigate("settings"));
  useTauriEvent<string>("open-recording-requested", (id) => setOpenId(id));
  const isRecording = recorder.state.status === "recording";
  const isDictating = dictation.state.status !== "idle";
  const [openId, setOpenId] = useState<string>();
  const isOnboarding = settings?.onboarded === false;
  // Its content stays until the small window is out of sight. Rust then tells it.
  const [hasSmallWindow, setHasSmallWindow] = useState(false);
  useEffect(() => {
    if (isOnboarding) setHasSmallWindow(true);
  }, [isOnboarding]);
  useTauriEvent("onboarding-closed", () => setHasSmallWindow(false));
  // Started from the tray, the pill or a shortcut. Who does that needs no welcome.
  const isPastOnboarding = isOnboarding && (isRecording || isDictating);
  useEffect(() => {
    if (isPastOnboarding) save({ onboarded: true });
  });
  const { recordings, isLoading } = useRecordings(openId);
  const library = useLibrary(recordings);

  const openRecording = recordings.find(({ id }) => id === openId);

  function navigate(next: Screen) {
    setOpenId(undefined);
    setScreen(next);
    // Out of the settings, they start over the next time.
    if (next !== "settings") setSettingsCategory("general");
  }

  function openStorage() {
    navigate("settings");
    setSettingsCategory("storage");
  }

  function openIntegrations() {
    navigate("settings");
    setSettingsCategory("integrations");
  }

  function handleQueryChange(query: string) {
    library.setQuery(query);
    navigate("recordings");
  }

  function dismissNotice(id: number) {
    setNotices((notices) => notices.filter((notice) => notice.id !== id));
  }

  // Nothing until the settings come, so that a new user does not see the home for an instant.
  if (!settings || isOnboarding || hasSmallWindow) {
    return (
      <WindowFrame isCompact={settings !== undefined} notices={notices} onDismissNotice={dismissNotice}>
        {settings && (
          <Onboarding
            audioSources={defaultSources}
            onFinish={() => save({ onboarded: true })}
            onError={notify}
          />
        )}
        <TextMenu onFailure={notify} />
      </WindowFrame>
    );
  }

  return (
    <AppShell
      audioSources={audioSources}
      recorder={recorder}
      isDictating={isDictating}
      recordings={recordings}
      notices={notices}
      onDismissNotice={dismissNotice}
      screen={screen}
      openTitle={openRecording?.title}
      onNavigate={navigate}
      onOpenRecording={setOpenId}
      onOpenStorage={openStorage}
      query={library.query}
      onQueryChange={handleQueryChange}
    >
      {openRecording ? (
        <RecordingDetail
          key={openRecording.id}
          recording={openRecording}
          isPlayerLocked={isRecording || isDictating}
          obsidianVault={settings?.obsidianVault ?? null}
          summaryProvider={settings?.summaryProvider ?? null}
          onOpenIntegrations={openIntegrations}
          onBack={() => setOpenId(undefined)}
          onError={notify}
        />
      ) : screen === "home" ? (
        <Home
          audioSources={audioSources}
          recorder={recorder}
          isDictating={isDictating}
          recordings={recordings}
          onShowAllRecordings={() => navigate("recordings")}
          onOpenRecording={setOpenId}
          onError={notify}
        />
      ) : screen === "recordings" ? (
        <Recordings
          library={library}
          recorder={recorder}
          isLoading={isLoading}
          isPlayerLocked={isRecording || isDictating}
          onOpen={setOpenId}
          onError={notify}
        />
      ) : screen === "dictation" ? (
        <Dictation
          dictation={dictation}
          microphone={audioSources.microphone}
          isRecording={isRecording}
        />
      ) : (
        <Settings
          category={settingsCategory}
          onCategoryChange={setSettingsCategory}
          settings={settings}
          save={save}
          defaultSources={defaultSources}
          isRecording={isRecording}
          isDictating={isDictating}
          onError={notify}
        />
      )}
      <TextMenu onFailure={notify} />
    </AppShell>
  );
}
