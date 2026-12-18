//! Whether the operating system writes the time with 12 or 24 hours.

use super::Clock;

/// `None` when the system does not say.
pub fn read() -> Option<Clock> {
    #[cfg(target_os = "linux")]
    return gnome_clock().or_else(locale_clock);
    #[cfg(target_os = "windows")]
    return windows_clock();
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    return None;
}

/// GNOME has a setting of its own, apart from the regional formats.
#[cfg(target_os = "linux")]
fn gnome_clock() -> Option<Clock> {
    use gio::prelude::SettingsExt;

    const SCHEMA: &str = "org.gnome.desktop.interface";
    const KEY: &str = "clock-format";

    let desktop = std::env::var("XDG_CURRENT_DESKTOP").ok()?;
    // Other desktops may have the schema installed, with a value that the user never chose.
    if !desktop.split(':').any(|name| name == "GNOME") {
        return None;
    }
    // Reading a schema or a key that does not exist would abort the app.
    let schema = gio::SettingsSchemaSource::default()?.lookup(SCHEMA, true)?;
    if !schema.has_key(KEY) {
        return None;
    }
    match gio::Settings::new(SCHEMA).string(KEY).as_str() {
        "12h" => Some(Clock::TwelveHour),
        "24h" => Some(Clock::TwentyFourHour),
        _ => None,
    }
}

/// From the regional formats, as in `LC_TIME`.
#[cfg(target_os = "linux")]
fn locale_clock() -> Option<Clock> {
    use std::{ffi::CStr, ptr};

    // SAFETY: the name is a valid C string. The format belongs to the locale, and is copied before
    // the locale is freed.
    let format = unsafe {
        let locale = libc::newlocale(libc::LC_TIME_MASK, c"".as_ptr(), ptr::null_mut());
        if locale.is_null() {
            return None;
        }
        let format = CStr::from_ptr(libc::nl_langinfo_l(libc::T_FMT, locale))
            .to_string_lossy()
            .into_owned();
        libc::freelocale(locale);
        format
    };
    clock_of_strftime(&format)
}

/// From the short time in the regional settings, which the user can change.
#[cfg(target_os = "windows")]
fn windows_clock() -> Option<Clock> {
    use windows_sys::Win32::Globalization::{GetLocaleInfoEx, LOCALE_SSHORTTIME};

    // The longest format that Windows allows, with the final zero.
    let mut buffer = [0u16; 80];
    // SAFETY: the size is the one of the buffer. A null name means the locale of the user.
    let length = unsafe {
        GetLocaleInfoEx(
            std::ptr::null(),
            LOCALE_SSHORTTIME,
            buffer.as_mut_ptr(),
            buffer.len() as i32,
        )
    };
    // The length counts the final zero. It is 0 after an error.
    let length = usize::try_from(length).ok()?.checked_sub(1)?;
    clock_of_windows(&String::from_utf16_lossy(&buffer[..length]))
}

/// Reads a format such as `%T` or `%I:%M:%S %p`.
#[cfg(any(target_os = "linux", test))]
fn clock_of_strftime(format: &str) -> Option<Clock> {
    format.split('%').skip(1).find_map(|field| {
        // Between the `%` and the letter there may be flags, as in `%-I`.
        match field
            .trim_start_matches(['-', '_', '0', '^', '#', 'E', 'O'])
            .chars()
            .next()?
        {
            'I' | 'l' | 'r' => Some(Clock::TwelveHour),
            'H' | 'k' | 'T' | 'R' => Some(Clock::TwentyFourHour),
            _ => None,
        }
    })
}

/// Reads a format such as `HH:mm` or `h:mm tt`. Texts come between quotes, as in `HH'h'mm`.
#[cfg(any(target_os = "windows", test))]
fn clock_of_windows(format: &str) -> Option<Clock> {
    format
        .split('\'')
        .step_by(2)
        .flat_map(str::chars)
        .find_map(|letter| match letter {
            'h' => Some(Clock::TwelveHour),
            'H' => Some(Clock::TwentyFourHour),
            _ => None,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_formats_of_linux() {
        assert_eq!(clock_of_strftime("%T"), Some(Clock::TwentyFourHour));
        assert_eq!(clock_of_strftime("%H:%M:%S"), Some(Clock::TwentyFourHour));
        assert_eq!(clock_of_strftime("%r"), Some(Clock::TwelveHour));
        assert_eq!(clock_of_strftime("%I:%M:%S %p"), Some(Clock::TwelveHour));
        assert_eq!(clock_of_strftime("%p %-I:%M"), Some(Clock::TwelveHour));
        assert_eq!(clock_of_strftime(""), None);
    }

    #[test]
    fn reads_the_formats_of_windows() {
        assert_eq!(clock_of_windows("HH:mm"), Some(Clock::TwentyFourHour));
        assert_eq!(clock_of_windows("h:mm tt"), Some(Clock::TwelveHour));
        assert_eq!(clock_of_windows("tt h:mm"), Some(Clock::TwelveHour));
        assert_eq!(clock_of_windows("H'h'mm"), Some(Clock::TwentyFourHour));
        assert_eq!(clock_of_windows("'h' HH:mm"), Some(Clock::TwentyFourHour));
        assert_eq!(clock_of_windows(""), None);
    }

    /// Depends on the computer, so it only shows the answer:
    /// `LC_TIME=en_US.UTF-8 cargo test shows_the_clock -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn shows_the_clock_of_the_system() {
        println!("system clock: {:?}", read());
    }
}
