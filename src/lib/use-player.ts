import { invoke, isTauri } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";
import type { AudioSources } from "./use-audio-sources";
import { useTauriEvent } from "./use-tauri-event";

/** Mirrors `PlayerState` in src-tauri/src/player.rs. */
type PlayerState = {
  id: string | null;
  isPlaying: boolean;
  positionSeconds: number;
  durationSeconds: number;
  muted: (keyof AudioSources)[];
  /** From 0 to 1. */
  volume: number;
  trackVolumes: [keyof AudioSources, number][];
  speed: number;
};

export type RecordingPlayer = ReturnType<typeof usePlayer>;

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
  async function perform(action: () => Promise<unknown>) {
    try {
      if (!isLoaded) await invoke("player_load", { id });
      await action();
    } catch (error) {
      onError(String(error));
    }
  }

  const run = (command: string, args?: Record<string, unknown>) =>
    perform(() => invoke(command, args));

  const isPlaying = isLoaded && state.isPlaying;
  const muted = isLoaded ? state.muted : [];

  const trackVolumes: Partial<Record<keyof AudioSources, number>> = isLoaded
    ? Object.fromEntries(state.trackVolumes)
    : {};

  return {
    isPlaying,
    positionSeconds: isLoaded ? state.positionSeconds : 0,
    muted,
    volume: isLoaded ? state.volume : 1,
    trackVolumes,
    speed: isLoaded ? state.speed : 1,
    toggle: () => void run(isPlaying ? "player_pause" : "player_play"),
    seek: (seconds: number) => run("player_seek", { seconds }),
    playFrom: (seconds: number) =>
      void perform(async () => {
        await invoke("player_seek", { seconds });
        await invoke("player_play");
      }),
    setVolume: (volume: number) => void run("player_set_volume", { volume }),
    setTrackVolume: (kind: keyof AudioSources, volume: number) =>
      void run("player_set_track_volume", { kind, volume }),
    setSpeed: (speed: number) => void run("player_set_speed", { speed }),
    toggleMuted: (kind: keyof AudioSources) =>
      void run("player_set_muted", { kind, muted: !muted.includes(kind) }),
  };
}

export type LibraryPlayer = ReturnType<typeof useLibraryPlayer>;

/**
 * Plays any of `ids`, one at a time, and stops one that leaves them: its button is gone. Leaves
 * the position out, or the whole library would render again 10 times per second.
 */
export function useLibraryPlayer(ids: string[], onError: (message: string) => void) {
  const [loadedId, setLoadedId] = useState<string | null>(null);
  const [isPlaying, setIsPlaying] = useState(false);
  const isMounted = useRef(false);
  useTauriEvent<PlayerState>("player-state", (state) => {
    setLoadedId(state.id);
    setIsPlaying(state.isPlaying);
  });

  useEffect(() => {
    if (!isTauri()) return;
    isMounted.current = true;
    return () => {
      isMounted.current = false;
      void invoke("player_close");
    };
  }, []);

  const playingId = isPlaying ? loadedId : null;
  const isGone = playingId !== null && !ids.includes(playingId);
  useEffect(() => {
    if (isGone) void invoke("player_pause");
  }, [isGone]);

  async function toggle(id: string) {
    try {
      if (id === playingId) {
        await invoke("player_pause");
        return;
      }
      if (id !== loadedId) await invoke("player_load", { id });
      // The screen may have closed the player while the files were opening.
      if (isMounted.current) await invoke("player_play");
      else await invoke("player_close");
    } catch (error) {
      onError(String(error));
    }
  }

  return { playingId, toggle: (id: string) => void toggle(id) };
}
