import { useState } from "react";
import { AppShell } from "@/components/layout/AppShell";
import { recordings } from "@/data/recordings";
import { Home } from "@/features/home/Home";
import { Recordings } from "@/features/recordings/Recordings";
import { useLibrary } from "@/features/recordings/use-library";
import type { Screen } from "@/lib/screens";
import { useAudioSources } from "@/lib/use-audio-sources";
import { useRecorder } from "@/lib/use-recorder";
import { useTauriEvent } from "@/lib/use-tauri-event";

export function App() {
  const [screen, setScreen] = useState<Screen>("home");
  const audioSources = useAudioSources();
  const [notice, setNotice] = useState<string>();
  useTauriEvent("notice", setNotice);
  const recorder = useRecorder(audioSources, setNotice);
  const library = useLibrary(recordings);

  function handleQueryChange(query: string) {
    library.setQuery(query);
    setScreen("recordings");
  }

  return (
    <AppShell
      audioSources={audioSources}
      recorder={recorder}
      notice={notice}
      onDismissNotice={() => setNotice(undefined)}
      screen={screen}
      onNavigate={setScreen}
      query={library.query}
      onQueryChange={handleQueryChange}
    >
      {screen === "home" ? (
        <Home
          audioSources={audioSources}
          recorder={recorder}
          onShowAllRecordings={() => setScreen("recordings")}
        />
      ) : (
        <Recordings library={library} recorder={recorder} />
      )}
    </AppShell>
  );
}
