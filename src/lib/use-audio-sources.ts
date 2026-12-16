import { useState } from "react";
import { usePolledCommand } from "./use-polled-command";

const REFRESH_INTERVAL_MS = 5_000;

/** Mirrors `AudioDevice` in src-tauri/src/audio.rs. */
export type AudioDevice = {
  id: string;
  name: string;
  isDefault: boolean;
};

type AudioDevices = {
  inputs: AudioDevice[];
  outputs: AudioDevice[];
};

export type AudioSource = {
  isLoading: boolean;
  devices: AudioDevice[];
  systemDefault: AudioDevice | undefined;
  /** Device in use: the chosen one or the system default. Undefined when there is none. */
  selected: AudioDevice | undefined;
  /** Whether the device in use follows the system default instead of a choice. */
  isFollowingDefault: boolean;
  select: (deviceId: string) => void;
  followDefault: () => void;
};

export type AudioSources = {
  microphone: AudioSource;
  system: AudioSource;
};

/**
 * Follows the system default until a device is chosen. A chosen device that gets
 * unplugged falls back to the default, and is used again once it returns.
 */
function useAudioSource(devices: AudioDevice[] = [], isLoading: boolean): AudioSource {
  const [chosenId, setChosenId] = useState<string>();

  const chosen = devices.find((device) => device.id === chosenId);
  const systemDefault = devices.find((device) => device.isDefault);

  return {
    isLoading,
    devices,
    systemDefault,
    selected: chosen ?? systemDefault ?? devices[0],
    isFollowingDefault: chosen === undefined && systemDefault !== undefined,
    select: setChosenId,
    followDefault: () => setChosenId(undefined),
  };
}

/** Real audio devices: the microphone and the output whose sound will be recorded. */
export function useAudioSources(): AudioSources {
  const devices = usePolledCommand<AudioDevices>("list_audio_devices", REFRESH_INTERVAL_MS);
  const isLoading = devices === undefined;

  return {
    microphone: useAudioSource(devices?.inputs, isLoading),
    system: useAudioSource(devices?.outputs, isLoading),
  };
}
