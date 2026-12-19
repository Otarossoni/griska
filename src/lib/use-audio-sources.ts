import { useState } from "react";
import { usePolledCommand } from "./use-polled-command";
import type { Settings } from "./use-settings";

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
  /** Used until another device is chosen. */
  defaultDevice: AudioDevice | undefined;
  /** Whether the default is the one of the system, and not one from the settings. */
  isSystemDefault: boolean;
  /** Device in use: the chosen one or the default. Undefined when there is none. */
  selected: AudioDevice | undefined;
  /** Whether the device in use follows the default instead of a choice. */
  isFollowingDefault: boolean;
  /** Whether the device from the settings is unplugged, and another one takes its place. */
  isReplacingSaved: boolean;
  /** Left out of the recordings by the settings. */
  isOff: boolean;
  select: (deviceId: string) => void;
  followDefault: () => void;
};

export type AudioSources = {
  microphone: AudioSource;
  system: AudioSource;
};

/** What to ask Rust to open. A source that is off or has no device is left out. */
export function requestedDevices({ microphone, system }: AudioSources) {
  const idOf = ({ isOff, selected }: AudioSource) => (isOff ? undefined : selected?.id);
  return { microphoneId: idOf(microphone), systemId: idOf(system) };
}

type Choice = {
  /** `null` follows the system default. `undefined` while the settings load. */
  chosenId: string | null | undefined;
  choose: (deviceId: string | null) => void;
  isOff?: boolean;
};

/**
 * Follows the system default until a device is chosen. A chosen device that gets
 * unplugged falls back to the default, and is used again once it returns.
 */
export function audioSource(
  found: AudioDevice[] | null | undefined,
  { chosenId, choose, isOff = false }: Choice,
): AudioSource {
  const isLoading = found === undefined || chosenId === undefined;
  // Until both are known, the device in use could be the wrong one.
  const devices = isLoading ? [] : (found ?? []);
  const chosen = devices.find((device) => device.id === chosenId);
  const systemDefault = devices.find((device) => device.isDefault);

  return {
    isLoading,
    devices,
    defaultDevice: systemDefault,
    isSystemDefault: true,
    selected: chosen ?? systemDefault ?? devices[0],
    isFollowingDefault: chosen === undefined && systemDefault !== undefined,
    isReplacingSaved: devices.length > 0 && chosenId !== null && chosen === undefined,
    isOff,
    select: choose,
    followDefault: () => choose(null),
  };
}

/**
 * Lets another device be used for now, on top of the default from the settings. If it gets
 * unplugged, the default is used until it returns.
 */
export function withTemporaryChoice(
  base: AudioSource,
  temporaryId: string | undefined,
  choose: (deviceId: string | undefined) => void,
): AudioSource {
  const temporary = base.devices.find((device) => device.id === temporaryId);
  return {
    ...base,
    defaultDevice: base.selected,
    isSystemDefault: base.isFollowingDefault,
    selected: temporary ?? base.selected,
    isFollowingDefault: temporary === undefined,
    select: choose,
    followDefault: () => choose(undefined),
  };
}

/** Real audio devices: the microphone and the output whose sound will be recorded. */
export function useAudioSources(
  settings: Settings | undefined,
  save: (change: Partial<Settings>) => void,
): {
  /** What to record. A device chosen here is used until the app closes. */
  inUse: AudioSources;
  /** The defaults of the app. A device chosen here is saved, and is used at once. */
  defaults: AudioSources;
} {
  const devices = usePolledCommand<AudioDevices>("list_audio_devices", REFRESH_INTERVAL_MS);
  const [temporaryMicrophone, setTemporaryMicrophone] = useState<string>();
  const [temporarySystem, setTemporarySystem] = useState<string>();

  const defaults: AudioSources = {
    microphone: audioSource(devices && devices.inputs, {
      chosenId: settings?.microphoneId,
      choose: (microphoneId) => {
        setTemporaryMicrophone(undefined);
        save({ microphoneId });
      },
    }),
    system: audioSource(devices && devices.outputs, {
      chosenId: settings?.systemId,
      choose: (systemId) => {
        setTemporarySystem(undefined);
        save({ systemId });
      },
      isOff: settings?.captureSystem === false,
    }),
  };

  return {
    inUse: {
      microphone: withTemporaryChoice(
        defaults.microphone,
        temporaryMicrophone,
        setTemporaryMicrophone,
      ),
      system: withTemporaryChoice(defaults.system, temporarySystem, setTemporarySystem),
    },
    defaults,
  };
}
