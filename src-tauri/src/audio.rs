use std::sync::Arc;
#[cfg(any(target_os = "linux", test))]
use std::sync::{Mutex, PoisonError};

use cpal::traits::{DeviceTrait, HostTrait};
use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioDevice {
    /// Stable identifier, meant to find the same device again later.
    id: String,
    name: String,
    is_default: bool,
}

#[derive(Debug, Serialize)]
pub struct AudioDevices {
    inputs: Vec<AudioDevice>,
    outputs: Vec<AudioDevice>,
}

/// PulseAudio exposes the sound of each output as an extra input, a "monitor".
/// Those are not microphones, so they must not be offered as such.
fn is_monitor(device_id: &str) -> bool {
    cfg!(target_os = "linux") && device_id.ends_with(".monitor")
}

pub fn device_id(device: &cpal::Device) -> Option<String> {
    device.id().ok().map(|id| id.to_string())
}

/// Skips devices that disappear or fail while being described, so that a single
/// faulty device does not hide the others.
/// Whether a stream stops for good after this error.
///
/// Backends end the stream on errors they do not classify, so only the ones known to be
/// harmless are left out. Otherwise the app would seem to work without any audio.
pub fn is_fatal(kind: cpal::ErrorKind) -> bool {
    use cpal::ErrorKind::{DeviceChanged, RealtimeDenied, Xrun};
    !matches!(kind, DeviceChanged | RealtimeDenied | Xrun)
}

fn describe(
    devices: impl Iterator<Item = cpal::Device>,
    default: Option<cpal::Device>,
) -> Vec<AudioDevice> {
    let default_id = default.as_ref().and_then(device_id);

    devices
        .filter_map(|device| {
            let id = device_id(&device)?;
            let name = device.description().ok()?.name().to_owned();
            let is_default = default_id.as_ref() == Some(&id);
            Some(AudioDevice {
                id,
                name,
                is_default,
            })
        })
        .filter(|device| !is_monitor(&device.id))
        .collect()
}

/// A value created once and replaced only when it stops working.
#[cfg(any(target_os = "linux", test))]
struct Shared<T>(Mutex<Option<Arc<T>>>);

#[cfg(any(target_os = "linux", test))]
impl<T> Shared<T> {
    fn get<E>(
        &self,
        works: impl FnOnce(&T) -> bool,
        create: impl FnOnce() -> Result<T, E>,
    ) -> Result<Arc<T>, E> {
        let mut shared = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(current) = shared.take() {
            if works(&current) {
                return Ok(shared.insert(current).clone());
            }
        }
        let created = Arc::new(create()?);
        *shared = Some(created.clone());
        Ok(created)
    }
}

/// PipeWire is covered too, through its PulseAudio server. The raw ALSA fallback of
/// `default_host` is avoided because it lists plugins as if they were devices.
///
/// The connection is shared because the PulseAudio client never closes it, even when
/// dropped. One per call would use up the limit of the server in a few minutes, and then
/// no program could play or record.
#[cfg(target_os = "linux")]
pub fn audio_host() -> Result<Arc<cpal::Host>, cpal::Error> {
    static HOST: Shared<cpal::Host> = Shared(Mutex::new(None));
    HOST.get(
        |host| host.devices().is_ok(),
        || cpal::host_from_id(cpal::HostId::PulseAudio),
    )
}

#[cfg(not(target_os = "linux"))]
pub fn audio_host() -> Result<Arc<cpal::Host>, cpal::Error> {
    Ok(Arc::new(cpal::default_host()))
}

fn audio_devices() -> Result<AudioDevices, cpal::Error> {
    let host = audio_host()?;

    Ok(AudioDevices {
        inputs: describe(host.input_devices()?, host.default_input_device()),
        outputs: describe(host.output_devices()?, host.default_output_device()),
    })
}

#[tauri::command(async)]
pub fn list_audio_devices() -> Result<AudioDevices, String> {
    audio_devices().map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(target_os = "linux")]
    fn recognizes_output_monitors() {
        assert!(is_monitor(
            "pulseaudio:alsa_output.usb-headset.analog-stereo.monitor"
        ));
        assert!(!is_monitor("pulseaudio:alsa_input.usb-mic.mono-fallback"));
    }

    #[test]
    fn keeps_one_connection_until_it_fails() {
        let shared = Shared(Mutex::new(None));
        let get = |works, next: Result<u32, &'static str>| shared.get(|_| works, || next);

        assert_eq!(get(true, Err("no server")), Err("no server"));
        assert_eq!(get(true, Ok(1)).as_deref(), Ok(&1));
        assert_eq!(get(true, Ok(2)).as_deref(), Ok(&1));
        // The audio server restarted.
        assert_eq!(get(false, Err("no server")), Err("no server"));
        assert_eq!(get(true, Ok(3)).as_deref(), Ok(&3));
    }

    #[test]
    fn unknown_stream_errors_are_fatal() {
        use cpal::ErrorKind;
        for kind in [
            ErrorKind::DeviceNotAvailable,
            ErrorKind::StreamInvalidated,
            ErrorKind::BackendError,
        ] {
            assert!(is_fatal(kind), "{kind:?}");
        }
        for kind in [
            ErrorKind::Xrun,
            ErrorKind::DeviceChanged,
            ErrorKind::RealtimeDenied,
        ] {
            assert!(!is_fatal(kind), "{kind:?}");
        }
    }

    /// Needs a machine with an audio server: `cargo test -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn lists_devices_without_leaking_connections() {
        println!("{:#?}", audio_devices().unwrap());

        let open_files = || std::fs::read_dir("/proc/self/fd").map_or(0, |dir| dir.count());
        let threads = || std::fs::read_dir("/proc/self/task").map_or(0, |dir| dir.count());
        let before = (open_files(), threads());
        for _ in 0..50 {
            audio_devices().unwrap();
        }
        std::thread::sleep(std::time::Duration::from_secs(1));
        let after = (open_files(), threads());

        println!("(files, threads) before {before:?}, after {after:?}");
        assert!(after.0 <= before.0 + 5 && after.1 <= before.1 + 5);
    }
}
