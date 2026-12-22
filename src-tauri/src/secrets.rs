//! Keys of the user, kept in the password vault of the system: Secret Service on Linux, Credential
//! Manager on Windows and Keychain on macOS. Never in a file of the app.

use keyring_core::{Entry, Error};

use crate::summary::{Provider, SummaryError};

/// The identifier of the app.
const SERVICE: &str = "com.otarossoni.griska";

fn name(provider: Provider) -> &'static str {
    match provider {
        Provider::OpenAi => "openai",
        Provider::Anthropic => "anthropic",
        Provider::DeepSeek => "deepseek",
        Provider::OpenRouter => "openrouter",
    }
}

pub fn save(provider: Provider, key: &str) -> Result<(), SummaryError> {
    save_as(name(provider), key)
}

/// `NotConnected` when there is none.
pub fn load(provider: Provider) -> Result<String, SummaryError> {
    load_as(name(provider))
}

/// Also fine when there is none.
pub fn delete(provider: Provider) -> Result<(), SummaryError> {
    delete_as(name(provider))
}

/// The key as the user pasted it, without what comes along.
pub fn clean_key(key: &str) -> Result<&str, SummaryError> {
    let key = key.trim();
    if key.is_empty() || !key.chars().all(|character| character.is_ascii_graphic()) {
        return Err(SummaryError::InvalidKey);
    }
    Ok(key)
}

/// Reaches the vault each time: `keyring` tries only once, and a vault that starts after the app would
/// never be found.
#[cfg(target_os = "linux")]
fn entry(name: &str) -> Result<Entry, Error> {
    use keyring_core::api::CredentialStoreApi;
    zbus_secret_service_keyring_store::Store::new()?.build(SERVICE, name, None)
}

/// The vault is a part of the system, and is always there.
#[cfg(not(target_os = "linux"))]
fn entry(name: &str) -> Result<Entry, Error> {
    keyring::Entry::new(SERVICE, name).map(|entry| entry.inner)
}

fn save_as(name: &str, key: &str) -> Result<(), SummaryError> {
    entry(name)
        .and_then(|entry| entry.set_password(key))
        .map_err(explain)
}

fn load_as(name: &str) -> Result<String, SummaryError> {
    entry(name)
        .and_then(|entry| entry.get_password())
        .map_err(explain)
}

fn delete_as(name: &str) -> Result<(), SummaryError> {
    match entry(name).and_then(|entry| entry.delete_credential()) {
        Err(Error::NoEntry) => Ok(()),
        result => result.map_err(explain),
    }
}

fn explain(error: Error) -> SummaryError {
    match error {
        Error::NoEntry => SummaryError::NotConnected,
        error => {
            // Without its details, which may have the key.
            eprintln!("Could not use the password vault: {error}");
            SummaryError::Vault
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pasted_key_is_trimmed() {
        assert_eq!(clean_key(" sk-a\n"), Ok("sk-a"));
    }

    #[test]
    fn an_empty_key_is_refused() {
        assert_eq!(clean_key(" \n"), Err(SummaryError::InvalidKey));
        // It would break the request.
        assert_eq!(clean_key("sk-a\nsk-b"), Err(SummaryError::InvalidKey));
    }

    #[test]
    #[ignore = "writes to the vault of the system"]
    fn keeps_a_key_in_the_real_vault() {
        let name = "griska-test";
        delete_as(name).unwrap();
        assert_eq!(load_as(name), Err(SummaryError::NotConnected));

        save_as(name, "sk-a").unwrap();
        save_as(name, "sk-b").unwrap();

        assert_eq!(load_as(name).as_deref(), Ok("sk-b"));
        delete_as(name).unwrap();
        delete_as(name).unwrap();
        assert_eq!(load_as(name), Err(SummaryError::NotConnected));
    }

    /// Needs a bus of its own, without a vault that starts by itself, and `gnome-keyring-daemon`.
    #[test]
    #[cfg(target_os = "linux")]
    #[ignore = "needs a bus without a vault"]
    fn a_vault_that_starts_later_is_used() {
        assert_eq!(save_as("griska-test", "sk-a"), Err(SummaryError::Vault));

        let start = "printf x | gnome-keyring-daemon --unlock --components=secrets --daemonize";
        let started = std::process::Command::new("sh")
            .args(["-c", start])
            .status();
        assert!(started.unwrap().success());

        save_as("griska-test", "sk-a").unwrap();
        assert_eq!(load_as("griska-test").as_deref(), Ok("sk-a"));
        delete_as("griska-test").unwrap();
    }
}
