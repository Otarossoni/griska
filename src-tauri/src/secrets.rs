//! Keys of the user, kept in the password vault of the system: Secret Service on Linux, Credential
//! Manager on Windows and Keychain on macOS. Never in a file of the app.

use keyring::{Entry, Error};

use crate::summary::{Provider, SummaryError};

/// The identifier of the app.
const SERVICE: &str = "com.otarossoni.griska";

fn name(provider: Provider) -> &'static str {
    match provider {
        Provider::OpenAi => "openai",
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

fn save_as(name: &str, key: &str) -> Result<(), SummaryError> {
    Entry::new(SERVICE, name)
        .and_then(|entry| entry.set_password(key))
        .map_err(explain)
}

fn load_as(name: &str) -> Result<String, SummaryError> {
    Entry::new(SERVICE, name)
        .and_then(|entry| entry.get_password())
        .map_err(explain)
}

fn delete_as(name: &str) -> Result<(), SummaryError> {
    match Entry::new(SERVICE, name).and_then(|entry| entry.delete_credential()) {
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
}
