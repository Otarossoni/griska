//! On X11, WebKitGTK 2.54 cannot hand over the picture of the page with the driver of NVIDIA
//! (`Failed to create GBM buffer`), and the window stays empty. Through shared memory, it works:
//! the card still draws, and only the last step is a copy. The 2.52 of Ubuntu 24.04, which goes in
//! the AppImage, has no such problem, but its updates bring newer versions.

use std::{env, path::Path};

const FORCE_SHM: &str = "WEBKIT_DMABUF_RENDERER_FORCE_SHM";
/// Only there with the driver of NVIDIA itself. The free one, of Mesa, has no such problem.
const DRIVER: &str = "/proc/driver/nvidia/version";

/// As GTK chooses: the first of `GDK_BACKEND`, or Wayland when there is one.
fn is_x11(gdk_backend: Option<&str>, has_wayland: bool) -> bool {
    match gdk_backend.and_then(|backends| backends.split(',').next()) {
        Some("x11") => true,
        Some("wayland") => false,
        _ => !has_wayland,
    }
}

/// Must be called before any thread starts, because it may change the environment.
pub fn ensure_window_is_drawn() {
    let gdk_backend = env::var("GDK_BACKEND").ok();
    let has_wayland = env::var_os("WAYLAND_DISPLAY").is_some_and(|display| !display.is_empty());
    // Who already set it knows better.
    if env::var_os(FORCE_SHM).is_none()
        && is_x11(gdk_backend.as_deref(), has_wayland)
        && Path::new(DRIVER).exists()
    {
        env::set_var(FORCE_SHM, "1");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_backend_that_was_asked() {
        // As in the AppImage, even in a Wayland session.
        assert!(is_x11(Some("x11"), true));
        assert!(is_x11(Some("x11,wayland"), true));
        assert!(!is_x11(Some("wayland"), false));
        assert!(!is_x11(Some("wayland,x11"), true));
    }

    #[test]
    fn follows_the_session_when_nothing_was_asked() {
        assert!(is_x11(None, false));
        assert!(!is_x11(None, true));
        assert!(!is_x11(Some("*"), true));
    }
}
