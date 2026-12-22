//! Texts for the user, in the language of the interface.
//!
//! To add a language: write its catalog in a new file, like `en.rs`, and add it to `Language`.

mod de;
mod en;
mod es;
mod fr;
mod it;
mod pt_br;
mod ru;
mod system_clock;

use std::{
    fmt::Display,
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
};

use chrono::{DateTime, Datelike, FixedOffset, Timelike};
use serde::{Deserialize, Serialize};

/// A language of the interface. Mirrors `Language` in src/i18n/languages.ts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[serde(rename = "pt-BR")]
    PtBr,
    #[serde(rename = "en")]
    En,
    #[serde(rename = "de")]
    De,
    #[serde(rename = "es")]
    Es,
    #[serde(rename = "fr")]
    Fr,
    #[serde(rename = "it")]
    It,
    #[serde(rename = "ru")]
    Ru,
}

impl Language {
    pub const ALL: [Language; 7] = [
        Language::PtBr,
        Language::En,
        Language::De,
        Language::Es,
        Language::Fr,
        Language::It,
        Language::Ru,
    ];
    /// For a system whose language the app does not have.
    const FALLBACK: Language = Language::En;

    fn catalog(self) -> &'static Catalog {
        match self {
            Self::PtBr => &pt_br::CATALOG,
            Self::En => &en::CATALOG,
            Self::De => &de::CATALOG,
            Self::Es => &es::CATALOG,
            Self::Fr => &fr::CATALOG,
            Self::It => &it::CATALOG,
            Self::Ru => &ru::CATALOG,
        }
    }

    /// Takes a tag such as `pt-BR`, `pt_PT.UTF-8` or `en-US`. `None` for another language.
    fn from_tag(tag: &str) -> Option<Self> {
        let primary = tag.split(['-', '_', '.']).next()?.to_ascii_lowercase();
        match primary.as_str() {
            "pt" => Some(Self::PtBr),
            "en" => Some(Self::En),
            "de" => Some(Self::De),
            "es" => Some(Self::Es),
            "fr" => Some(Self::Fr),
            "it" => Some(Self::It),
            "ru" => Some(Self::Ru),
            _ => None,
        }
    }

    /// The first language of the system that the app has.
    pub fn of_system() -> Self {
        sys_locale::get_locales()
            .find_map(|tag| Self::from_tag(&tag))
            .unwrap_or(Self::FALLBACK)
    }

    /// The chosen language, or the one of the system when there is no choice.
    pub fn resolve(choice: Option<Language>) -> Self {
        choice.unwrap_or_else(Self::of_system)
    }
}

/// How the time is written. Mirrors `Clock` in src/lib/clock.ts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Clock {
    /// Follows the operating system.
    #[default]
    #[serde(rename = "system")]
    System,
    #[serde(rename = "12h")]
    TwelveHour,
    #[serde(rename = "24h")]
    TwentyFourHour,
}

impl Clock {
    /// The chosen clock, or the one of the system. A system that does not say leaves the usual one
    /// in the language of the interface.
    pub fn resolve(self, language: Language) -> Self {
        match self {
            Self::System => system_clock::read().unwrap_or(language.catalog().usual_clock),
            chosen => chosen,
        }
    }
}

/// The country of the system, as in `BR`. `LC_TIME` comes first, as the one of dates on Linux.
/// `None` when no tag has it.
pub fn system_region() -> Option<String> {
    ["LC_ALL", "LC_TIME"]
        .into_iter()
        .filter_map(|name| std::env::var(name).ok())
        .chain(sys_locale::get_locales())
        .find_map(|tag| region_of(&tag))
}

/// `BR` in `pt-BR` and `pt_BR.UTF-8`, `RS` in `sr-Latn-RS`.
fn region_of(tag: &str) -> Option<String> {
    tag.split(['.', '@'])
        .next()?
        .split(['-', '_'])
        .skip(1)
        .find(|part| part.len() == 2 && part.bytes().all(|byte| byte.is_ascii_alphabetic()))
        .map(str::to_ascii_uppercase)
}

/// Index in `Language::ALL`. Portuguese until the settings are read, which keeps the tests stable.
static CURRENT: AtomicUsize = AtomicUsize::new(0);

pub fn current() -> Language {
    Language::ALL
        .get(CURRENT.load(Ordering::Relaxed))
        .copied()
        .unwrap_or(Language::PtBr)
}

pub fn set_current(language: Language) {
    let index = Language::ALL.iter().position(|&other| other == language);
    CURRENT.store(index.unwrap_or(0), Ordering::Relaxed);
}

/// Whether the current times have AM and PM.
static TWELVE_HOUR_CLOCK: AtomicBool = AtomicBool::new(false);

/// The clock in use, already resolved: never `Clock::System`.
pub fn clock() -> Clock {
    if TWELVE_HOUR_CLOCK.load(Ordering::Relaxed) {
        Clock::TwelveHour
    } else {
        Clock::TwentyFourHour
    }
}

/// Takes a resolved clock.
pub fn set_clock(clock: Clock) {
    TWELVE_HOUR_CLOCK.store(clock == Clock::TwelveHour, Ordering::Relaxed);
}

/// The texts in the current language.
pub fn tr() -> &'static Catalog {
    current().catalog()
}

/// "Summary" in every language, starting with the current one.
pub fn summary_names() -> impl Iterator<Item = &'static str> {
    std::iter::once(current())
        .chain(Language::ALL)
        .map(|language| language.catalog().summary_name)
}

/// Replaces each `{name}` in `template` by its value.
pub fn fill(template: &str, values: &[(&str, &dyn Display)]) -> String {
    values
        .iter()
        .fold(template.to_owned(), |text, (name, value)| {
            text.replace(&format!("{{{name}}}"), &value.to_string())
        })
}

/// Warnings are saved in the recording, in the language of that moment. Gives one that the app
/// knows in the current language. Others stay as they are.
pub fn localize_warning(text: &str) -> String {
    Language::ALL
        .iter()
        .find_map(|language| {
            let warnings = language.catalog().saved_warnings();
            let index = warnings.iter().position(|warning| *warning == text)?;
            Some(tr().saved_warnings()[index].to_owned())
        })
        .unwrap_or_else(|| text.to_owned())
}

/// Every text for the user. Some are templates, filled by `fill`.
pub struct Catalog {
    // Library.
    pub recording_not_found: &'static str,
    pub recording_corrupted: &'static str,
    pub empty_title: &'static str,
    pub recording_busy: &'static str,
    pub deletion_pending: &'static str,
    /// `{error}`.
    pub recording_not_accessed: &'static str,
    pub recording_data_damaged: &'static str,
    /// Title of a new recording. `{day}`, `{month}` and `{time}`.
    /// With the variables that the user can also write in the settings.
    pub default_title: &'static str,
    /// What `{date}` becomes in a title.
    pub date: &'static str,
    pub months: [&'static str; 12],
    /// As in a date with the day.
    pub full_months: [&'static str; 12],
    /// From Sunday.
    pub weekdays: [&'static str; 7],
    /// `{day}`. English has its own rule.
    pub ordinal: &'static str,
    /// For a system that does not say how it writes the time.
    pub usual_clock: Clock,

    // Commands.
    /// `{error}`.
    pub settings_not_saved: &'static str,
    pub startup_not_changed: &'static str,
    /// `{error}`.
    pub audio_not_read: &'static str,
    /// `{error}`.
    pub folder_not_opened: &'static str,
    /// `{error}`.
    pub link_not_opened: &'static str,
    pub updates_not_checked: &'static str,
    pub stop_recording_to_listen: &'static str,
    pub finish_dictation_to_listen: &'static str,
    /// `{error}`.
    pub audio_not_opened: &'static str,
    pub transcript_not_read: &'static str,
    pub model_not_downloaded: &'static str,
    pub text_not_copied: &'static str,

    // Saved in the recording, so that the user knows what they will hear.
    pub track_not_recovered: &'static str,
    pub audio_not_recovered: &'static str,
    pub no_space_to_convert: &'static str,
    pub conversion_failed: &'static str,
    pub microphone_lost: &'static str,
    pub system_audio_lost: &'static str,
    pub audio_dropped: &'static str,
    pub microphone_not_recorded: &'static str,
    pub system_audio_not_recorded: &'static str,
    /// It may be muted, or the system may not allow it.
    pub microphone_silent: &'static str,
    /// Only on macOS. It may also be that nothing was playing.
    pub system_audio_silent: &'static str,

    // Recording.
    pub conversion_not_finished: &'static str,
    pub playback_failed: &'static str,
    /// Says how long the recorder waits: `LOST_PATIENCE`.
    pub devices_lost: &'static str,
    pub microphone_returned: &'static str,
    pub system_audio_returned: &'static str,
    pub stopped_low_disk: &'static str,
    pub stopped_max_duration: &'static str,
    pub stopped_devices_lost: &'static str,
    pub stopped_write_failed: &'static str,
    pub stopped_internal_error: &'static str,
    pub notification_started: &'static str,
    pub notification_saved: &'static str,
    pub notification_interrupted: &'static str,
    /// Only Linux asks for it.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub notification_open: &'static str,
    pub already_recording: &'static str,
    pub recording_not_started: &'static str,
    pub low_disk_to_start: &'static str,
    pub no_device_opened: &'static str,
    pub devices_in_use: &'static str,

    // Transcription.
    pub model_no_space: &'static str,
    pub model_offline: &'static str,
    pub model_damaged: &'static str,
    pub transcription_cancelled: &'static str,
    /// `{error}`.
    pub transcription_not_prepared: &'static str,
    /// `{error}`.
    pub recording_not_transcribed: &'static str,
    pub recording_audio_unreadable: &'static str,
    pub transcription_interrupted: &'static str,
    pub transcription_failed: &'static str,

    // Dictation.
    pub dictation_while_recording: &'static str,
    pub microphone_not_opened: &'static str,
    pub dictation_microphone_lost: &'static str,
    pub dictation_failed: &'static str,
    /// `{max}`.
    pub too_many_pinned: &'static str,
    /// `{error}`.
    pub history_not_saved: &'static str,
    /// `{error}`.
    pub history_not_read: &'static str,

    // Export and backup.
    pub export_choose_folder: &'static str,
    /// `{count}`, `{total}` and `{folder}`.
    pub export_done: &'static str,
    /// `{titles}`.
    pub copy_missing: &'static str,
    /// `{error}`.
    pub copy_failed: &'static str,
    pub export_inside_library: &'static str,
    pub export_no_space: &'static str,
    pub backup_choose_folder: &'static str,
    pub import_choose_folder: &'static str,
    /// `{count}`, `{total}` and `{folder}`.
    pub backup_done: &'static str,
    /// `{count}` and `{existing}`.
    pub import_done: &'static str,
    pub import_not_found: &'static str,
    pub import_no_space: &'static str,
    /// As in the transcript on the screen.
    pub speaker_microphone: &'static str,
    pub speaker_system: &'static str,
    pub no_speech: &'static str,
    /// Labels of the exported Markdown.
    pub markdown_date: &'static str,
    pub markdown_duration: &'static str,
    pub markdown_transcript: &'static str,
    /// Goes before the title of the recording, in the name and at the top of the file of a summary.
    pub summary_name: &'static str,
    pub summary_choose_file: &'static str,
    /// With `{file}`.
    pub summary_saved: &'static str,
    /// With `{error}`.
    pub summary_not_saved: &'static str,
    /// Of a summary that the user did not ask for. With `{title}` and `{error}`.
    pub summary_failed_alone: &'static str,
    pub summary_invalid_key: &'static str,
    pub summary_country: &'static str,
    pub summary_no_credit: &'static str,
    pub summary_too_many_requests: &'static str,
    pub summary_offline: &'static str,
    /// With `{model}`.
    pub summary_model_gone: &'static str,
    /// With `{model}`.
    pub summary_model_unfit: &'static str,
    /// With `{model}`.
    pub summary_no_host: &'static str,
    pub summary_refused: &'static str,
    pub summary_bad_answer: &'static str,
    pub summary_not_connected: &'static str,
    /// The keys are kept by the system, and it did not answer.
    pub summary_vault: &'static str,
    pub summary_no_speech: &'static str,
    pub summary_failed: &'static str,
    pub transcript_choose_file: &'static str,
    /// Kind of file in the save dialog.
    pub transcript_filter_text: &'static str,
    /// `{file}`.
    pub transcript_saved: &'static str,
    /// `{error}`.
    pub transcript_not_saved: &'static str,

    // Obsidian.
    pub obsidian_choose_vault: &'static str,
    pub obsidian_choose_folder: &'static str,
    pub obsidian_choose_template: &'static str,
    pub obsidian_template_unreadable: &'static str,
    pub obsidian_template_missing: &'static str,
    pub obsidian_not_a_vault: &'static str,
    pub obsidian_vault_missing: &'static str,
    pub obsidian_folder_invalid: &'static str,
    /// `{error}`.
    pub obsidian_not_sent: &'static str,

    // Tray menu.
    pub recording_while_dictating: &'static str,
    pub shortcuts_not_available: &'static str,
    // Some of the next are only shown on Linux. They exist on every system because, otherwise, each
    // language would need the same `cfg` on each of them.
    /// `{shortcut}`.
    pub shortcut_in_use: &'static str,
    /// `{shortcut}`, `{program}` and `{action}`.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub shortcut_taken: &'static str,
    pub shortcut_repeated: &'static str,
    pub shortcut_not_allowed: &'static str,
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub shortcut_refused: &'static str,
    /// `{error}`.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub shortcut_not_changed: &'static str,
    /// How the system lists the shortcut.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub shortcut_record: &'static str,
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub shortcut_pause: &'static str,
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub shortcut_dictate: &'static str,

    pub tray_new_recording: &'static str,
    pub tray_stop_recording: &'static str,
    pub tray_pause_recording: &'static str,
    pub tray_resume_recording: &'static str,
    pub tray_mute_microphone: &'static str,
    pub tray_unmute_microphone: &'static str,
    pub tray_mute_system: &'static str,
    pub tray_unmute_system: &'static str,
    pub tray_new_dictation: &'static str,
    pub tray_pause_dictation: &'static str,
    pub tray_resume_dictation: &'static str,
    pub tray_finish_dictation: &'static str,
    pub tray_open: &'static str,
    pub tray_settings: &'static str,
    pub tray_quit: &'static str,
}

impl Catalog {
    pub fn ordinal_day(&self, day: u32) -> String {
        let english = match (day % 10, day) {
            (1, 1 | 21 | 31) => "{day}st",
            (2, 2 | 22) => "{day}nd",
            (3, 3 | 23) => "{day}rd",
            _ => "{day}th",
        };
        let template = if self.ordinal.is_empty() {
            english
        } else {
            self.ordinal
        };
        fill(template, &[("day", &day)])
    }

    /// In the same order in every language.
    fn saved_warnings(&self) -> [&'static str; 11] {
        [
            self.track_not_recovered,
            self.audio_not_recovered,
            self.no_space_to_convert,
            self.conversion_failed,
            self.microphone_lost,
            self.system_audio_lost,
            self.audio_dropped,
            self.microphone_not_recorded,
            self.system_audio_not_recorded,
            self.microphone_silent,
            self.system_audio_silent,
        ]
    }
}

/// `Recording 14:30` for `Recording Dec 22, 14:30`. `None` when it is not the default title of a
/// recording of that moment, in any language, since it does not change with the one of the app.
pub fn default_title_without_date(title: &str, date: DateTime<FixedOffset>) -> Option<String> {
    let clocks = [Clock::TwentyFourHour, Clock::TwelveHour];
    Language::ALL.iter().find_map(|language| {
        let catalog = language.catalog();
        let month = catalog.months[date.month0() as usize];
        let day = fill(catalog.date, &[("day", &date.day()), ("month", &month)]);
        clocks.iter().find_map(|&clock| {
            let time = format_time(clock, date.hour(), date.minute());
            let full = fill(catalog.default_title, &[("date", &day), ("time", &time)]);
            let name = catalog.default_title.split_whitespace().next()?;
            (full == title).then(|| format!("{name} {time}"))
        })
    })
}

/// `14:30`, or `2:30 PM` with a 12-hour clock. The interface writes it the same way.
pub fn format_time(clock: Clock, hour: u32, minute: u32) -> String {
    if clock != Clock::TwelveHour {
        return format!("{hour:02}:{minute:02}");
    }
    let period = if hour < 12 { "AM" } else { "PM" };
    let hour = match hour % 12 {
        0 => 12,
        other => other,
    };
    format!("{hour}:{minute:02} {period}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_tags_of_every_system() {
        assert_eq!(Language::from_tag("pt-BR"), Some(Language::PtBr));
        assert_eq!(Language::from_tag("pt_PT.UTF-8"), Some(Language::PtBr));
        assert_eq!(Language::from_tag("en-US"), Some(Language::En));
        assert_eq!(Language::from_tag("EN"), Some(Language::En));
        assert_eq!(Language::from_tag("de-AT"), Some(Language::De));
        assert_eq!(Language::from_tag("es_MX.UTF-8"), Some(Language::Es));
        assert_eq!(Language::from_tag("fr-CA"), Some(Language::Fr));
        assert_eq!(Language::from_tag("it-IT"), Some(Language::It));
        assert_eq!(Language::from_tag("ru_RU.UTF-8"), Some(Language::Ru));
        assert_eq!(Language::from_tag("ja-JP"), None);
        assert_eq!(Language::from_tag(""), None);
    }

    #[test]
    fn reads_the_region_of_a_tag() {
        assert_eq!(region_of("pt-BR").as_deref(), Some("BR"));
        assert_eq!(region_of("es_MX.UTF-8").as_deref(), Some("MX"));
        assert_eq!(region_of("de_DE@euro").as_deref(), Some("DE"));
        assert_eq!(region_of("sr-Latn-RS").as_deref(), Some("RS"));
        assert_eq!(region_of("es"), None);
        assert_eq!(region_of("C.UTF-8"), None);
        assert_eq!(region_of(""), None);
    }

    #[test]
    fn a_choice_wins_over_the_system() {
        assert_eq!(Language::resolve(Some(Language::En)), Language::En);
        assert_eq!(Language::resolve(Some(Language::PtBr)), Language::PtBr);
    }

    #[test]
    fn fills_every_value() {
        let text = fill("{a} and {b}, {a}", &[("a", &1), ("b", &"two")]);
        assert_eq!(text, "1 and two, 1");
    }

    #[test]
    fn formats_both_clocks() {
        assert_eq!(format_time(Clock::TwentyFourHour, 14, 5), "14:05");
        assert_eq!(format_time(Clock::TwentyFourHour, 0, 30), "00:30");
        assert_eq!(format_time(Clock::TwelveHour, 14, 5), "2:05 PM");
        assert_eq!(format_time(Clock::TwelveHour, 0, 30), "12:30 AM");
        assert_eq!(format_time(Clock::TwelveHour, 12, 0), "12:00 PM");
    }

    #[test]
    fn a_chosen_clock_wins_over_the_system() {
        for clock in [Clock::TwelveHour, Clock::TwentyFourHour] {
            assert_eq!(clock.resolve(Language::En), clock);
            assert_eq!(clock.resolve(Language::PtBr), clock);
        }
        assert_ne!(Clock::System.resolve(Language::En), Clock::System);
    }

    #[test]
    fn saved_warnings_are_distinct_in_every_language() {
        for language in Language::ALL {
            let warnings = language.catalog().saved_warnings();
            for (index, warning) in warnings.iter().enumerate() {
                assert!(!warnings[..index].contains(warning), "{warning}");
            }
        }
    }

    #[test]
    fn templates_keep_their_values() {
        for language in Language::ALL {
            let catalog = language.catalog();
            for template in [
                catalog.recording_not_accessed,
                catalog.settings_not_saved,
                catalog.startup_not_changed,
                catalog.shortcut_not_changed,
                catalog.audio_not_read,
                catalog.folder_not_opened,
                catalog.link_not_opened,
                catalog.audio_not_opened,
                catalog.transcription_not_prepared,
                catalog.recording_not_transcribed,
                catalog.history_not_saved,
                catalog.history_not_read,
                catalog.copy_failed,
            ] {
                assert!(template.contains("{error}"), "{template}");
            }
            assert!(catalog.too_many_pinned.contains("{max}"));
            assert!(catalog.shortcut_in_use.contains("{shortcut}"));
            for value in ["{shortcut}", "{program}", "{action}"] {
                assert!(catalog.shortcut_taken.contains(value), "{value}");
            }
            assert!(catalog.copy_missing.contains("{titles}"));
            for value in ["{count}", "{total}", "{folder}"] {
                assert!(catalog.export_done.contains(value));
                assert!(catalog.backup_done.contains(value));
            }
            assert!(catalog.summary_saved.contains("{file}"));
            assert!(catalog.summary_not_saved.contains("{error}"));
            assert!(catalog.summary_model_gone.contains("{model}"));
            assert!(catalog.summary_model_unfit.contains("{model}"));
            assert!(catalog.summary_no_host.contains("{model}"));
            for value in ["{title}", "{error}"] {
                assert!(catalog.summary_failed_alone.contains(value));
            }
            for value in ["{count}", "{existing}"] {
                assert!(catalog.import_done.contains(value));
            }
            for value in ["{date}", "{time}"] {
                assert!(catalog.default_title.contains(value));
            }
            for value in ["{day}", "{month}"] {
                assert!(catalog.date.contains(value));
            }
        }
    }
}
