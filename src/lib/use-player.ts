import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import type { AudioSources } from "./use-audio-sources";
import { useTauriEvent } from "./use-tauri-event";

/** Mirrors `PlayerState` in src-tauri/src/player.rs. */
type PlayerState = {
  id: string | null;
  isPlaying: boolean;
  positionSeconds: number;
  durationSeconds: number;
  muted: (keyof AudioSources)[];
};

/** Plays one recording. The audio is released when the component goes away. */
export function usePlayer(id: string, onError: (message: string) => void) {
  const [state, setState] = useState<PlayerState>();
  useTauriEvent<PlayerState>("player-state", setState);

  useEffect(() => {
    if (!isTauri()) return;
    return () => void invoke("player_close");
  }, [id]);

  const isLoaded = state?.id === id;

  /** Loads on first use, and again if a recording or a deletion closed the player. */
  async function run(command: string, args?: Record<string, unknown>) {
    try {
      if (!isLoaded) await invoke("player_load", { id });
      await invoke(command, args);
    } catch (error) {
      onError(String(error));
    }
  }

  const isPlaying = isLoaded && state.isPlaying;
  const muted = isLoaded ? state.muted : [];

  return {
    isPlaying,
    positionSeconds: isLoaded ? state.positionSeconds : 0,
    muted,
    toggle: () => void run(isPlaying ? "player_pause" : "player_play"),
    seek: (seconds: number) => void run("player_seek", { seconds }),
    toggleMuted: (kind: keyof AudioSources) =>
      void run("player_set_muted", { kind, muted: !muted.includes(kind) }),
  };
}
