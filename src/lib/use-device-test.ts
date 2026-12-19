import { invoke } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";
import { requestedDevices, type AudioSources } from "./use-audio-sources";
import type { SourcePeaks } from "./use-recorder";
import { useTauriEvent } from "./use-tauri-event";

const NO_PEAKS: SourcePeaks = { microphone: null, system: null };

/**
 * Measures the devices in use without recording them. Rust owns the test, and ends it by itself
 * when a recording or a dictation starts. Leaving the screen ends it too.
 */
export function useDeviceTest(audioSources: AudioSources, onError: (message: string) => void) {
  const [isRunning, setIsRunning] = useState(false);
  const [isStarting, setIsStarting] = useState(false);
  const [peaks, setPeaks] = useState(NO_PEAKS);
  const { microphoneId, systemId } = requestedDevices(audioSources);
  const hasDevice = microphoneId !== undefined || systemId !== undefined;
  const devices = `${microphoneId}\n${systemId}`;
  /** What the test was last asked to measure. */
  const testedDevices = useRef<string>(undefined);

  useTauriEvent<boolean>("device-test-state", (next) => {
    setPeaks(NO_PEAKS);
    setIsRunning(next);
  });
  useTauriEvent<SourcePeaks>("device-test-levels", setPeaks);

  const stop = () => void invoke("stop_device_test").catch(console.error);

  async function start() {
    testedDevices.current = devices;
    setIsStarting(true);
    try {
      await invoke("start_device_test", { microphoneId, systemId });
    } catch (error) {
      onError(String(error));
    } finally {
      setIsStarting(false);
    }
  }

  // The test follows the choices made while it runs.
  useEffect(() => {
    if (!isRunning || isStarting || devices === testedDevices.current) return;
    if (hasDevice) void start();
    else stop();
  });

  useEffect(() => stop, []);

  return { isRunning, isStarting, peaks, hasDevice, start: () => void start(), stop };
}
