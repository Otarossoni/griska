import { useEffect, useState } from "react";
import { AppShell } from "@/components/layout/AppShell";
import { Dictation } from "@/features/dictation/Dictation";
import { Home } from "@/features/home/Home";
import { RecordingDetail } from "@/features/recordings/RecordingDetail";
import { Recordings } from "@/features/recordings/Recordings";
import { useLibrary } from "@/features/recordings/use-library";
import { Settings } from "@/features/settings/Settings";
import { useI18n } from "@/i18n/i18n";
import { useClock } from "@/lib/clock";
import type { Screen } from "@/lib/screens";
import { useAudioSources } from "@/lib/use-audio-sources";
import { useDictation } from "@/lib/use-dictation";
import { useRecorder } from "@/lib/use-recorder";
import { useRecordings } from "@/lib/use-recordings";
import { useSettings } from "@/lib/use-settings";
import { useTauriEvent } from "@/lib/use-tauri-event";

export function App() {
  // Everything renders again in another language or clock, including the texts made outside components.
  const { language } = useI18n();
  useClock();
  const [screen, setScreen] = useState<Screen>("home");
  const [notice, setNotice] = useState<string>();
  const { settings, save } = useSettings(setNotice);
  const { inUse: audioSources, defaults: defaultSources } = useAudioSources(settings, save);
  useTauriEvent("notice", setNotice);
  // A notice on the screen stays in the language it came in. It goes away instead.
  useEffect(() => setNotice(undefined), [language]);
  const ownRecorder = useRecorder(audioSources, settings?.confirmStop ?? false, setNotice);
  /** A recording is followed on the home, wherever it was started. */
  const recorder = {
    ...ownRecorder,
    start: () => {
      navigate("home");
      ownRecorder.start();
    },
  };
  useTauriEvent("new-recording-requested", recorder.start);
  const dictation = useDictation(audioSources.microphone, setNotice);
  /** A dictation started from the tray is followed on its screen. */
  useTauriEvent("new-dictation-requested", () => {
    navigate("dictation");
    dictation.start();
  });
  const isRecording = recorder.state.status === "recording";
  const isDictating = dictation.state.status !== "idle";
  const [openId, setOpenId] = useState<string>();
  const { recordings, isLoading } = useRecordings(openId);
  const library = useLibrary(recordings);

  const openRecording = recordings.find(({ id }) => id === openId);

  function navigate(next: Screen) {
    setOpenId(undefined);
    setScreen(next);
  }

  function handleQueryChange(query: string) {
    library.setQuery(query);
    navigate("recordings");
  }

  return (
    <AppShell
      audioSources={audioSources}
      recorder={recorder}
      isDictating={isDictating}
      recordings={recordings}
      notice={notice}
      onDismissNotice={() => setNotice(undefined)}
      screen={screen}
      openTitle={openRecording?.title}
      onNavigate={navigate}
      onOpenRecording={setOpenId}
      query={library.query}
      onQueryChange={handleQueryChange}
    >
      {openRecording ? (
        <RecordingDetail
          key={openRecording.id}
          recording={openRecording}
          isPlayerLocked={isRecording || isDictating}
          onBack={() => setOpenId(undefined)}
          onError={setNotice}
        />
      ) : screen === "home" ? (
        <Home
          audioSources={audioSources}
          recorder={recorder}
          isDictating={isDictating}
          recordings={recordings}
          onShowAllRecordings={() => navigate("recordings")}
          onOpenRecording={setOpenId}
        />
      ) : screen === "recordings" ? (
        <Recordings
          library={library}
          recorder={recorder}
          isLoading={isLoading}
          onOpen={setOpenId}
          onError={setNotice}
        />
      ) : screen === "dictation" ? (
        <Dictation
          dictation={dictation}
          microphone={audioSources.microphone}
          isRecording={isRecording}
        />
      ) : (
        <Settings
          settings={settings}
          save={save}
          defaultSources={defaultSources}
          isRecording={isRecording}
          isDictating={isDictating}
          onError={setNotice}
        />
      )}
    </AppShell>
  );
}
