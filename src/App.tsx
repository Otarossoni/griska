import { useState } from "react";
import { AppShell } from "@/components/layout/AppShell";
import { Home } from "@/features/home/Home";
import { RecordingDetail } from "@/features/recordings/RecordingDetail";
import { Recordings } from "@/features/recordings/Recordings";
import { useLibrary } from "@/features/recordings/use-library";
import { Settings } from "@/features/settings/Settings";
import type { Screen } from "@/lib/screens";
import { useAudioSources } from "@/lib/use-audio-sources";
import { useRecorder } from "@/lib/use-recorder";
import { useRecordings } from "@/lib/use-recordings";
import { useTauriEvent } from "@/lib/use-tauri-event";

export function App() {
  const [screen, setScreen] = useState<Screen>("home");
  const audioSources = useAudioSources();
  const [notice, setNotice] = useState<string>();
  useTauriEvent("notice", setNotice);
  const recorder = useRecorder(audioSources, setNotice);
  const { recordings, isLoading } = useRecordings();
  const library = useLibrary(recordings);

  const [openId, setOpenId] = useState<string>();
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
          isRecording={recorder.state.status === "recording"}
          onBack={() => setOpenId(undefined)}
          onError={setNotice}
        />
      ) : screen === "home" ? (
        <Home
          audioSources={audioSources}
          recorder={recorder}
          recordings={recordings}
          onShowAllRecordings={() => navigate("recordings")}
          onOpenRecording={setOpenId}
        />
      ) : screen === "recordings" ? (
        <Recordings library={library} recorder={recorder} isLoading={isLoading} onOpen={setOpenId} />
      ) : (
        <Settings onError={setNotice} />
      )}
    </AppShell>
  );
}
