//! Native API seat credentials. All operations block and belong on a worker.
//! Keep the namespace distinct from the bridge's host-only credentials.
use super::Config;
use super::provider::{Adapter, endpoint};
use baylee_client_core::llmseat::keys::{STORE_ENV, key_fault};
use baylee_client_core::social::sealing::hex;
use baylee_keyring::{Entry, Error};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

// Use the very same URL builder as the request. A fixed model keeps the
// credential usable across models on one provider. Hash the entire URL so
// even case-insensitive stores distinguish different tenant paths.
fn account(adapter: Adapter, base: &str) -> Result<String, ()> {
    let url = endpoint(adapter, base, "baylee-vault").map_err(|_| ())?;
    let protocol = match adapter {
        Adapter::OpenAi => "openai",
        Adapter::Anthropic => "anthropic",
        Adapter::Gemini => "gemini",
        Adapter::Bedrock => "bedrock",
    };
    let digest = hex(&Sha256::digest(url.as_str().as_bytes()));
    Ok(format!("{protocol}-{digest}"))
}

fn entry(config: &Config) -> Result<Entry, ()> {
    if std::env::var_os(STORE_ENV).is_some_and(|mode| mode == "off") {
        return Err(());
    }
    let user = account(config.adapter, &config.base)?;
    Entry::new("baylee-api-seat-v1", &user).map_err(|_| ())
}

fn optional<T>(result: Result<T, Error>) -> Result<Option<T>, ()> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(Error::NoEntry) => Ok(None),
        Err(_) => Err(()),
    }
}

pub(crate) fn contains(config: &Config) -> Result<bool, ()> {
    optional(entry(config)?.get_credential()).map(|found| found.is_some())
}

fn valid_key(key: &str) -> bool {
    key.is_ascii() && key_fault(key).is_none()
}

pub(crate) fn load(config: &Config) -> Result<Option<Zeroizing<String>>, ()> {
    let key = optional(entry(config)?.get_password().map(Zeroizing::new))?;
    if key.as_ref().is_some_and(|value| !valid_key(value)) {
        return Err(());
    }
    Ok(key)
}

pub(crate) fn save(config: &Config, key: &str) -> Result<(), ()> {
    if !valid_key(key) {
        return Err(());
    }
    entry(config)?.set_password(key).map_err(|_| ())
}

pub(crate) fn forget(config: &Config) -> Result<(), ()> {
    optional(entry(config)?.delete_credential()).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::{Adapter, Error, account, optional, valid_key};

    #[test]
    fn only_header_safe_keys_can_be_stored_or_loaded() {
        assert!(valid_key("example-123.abc"));
        for invalid in ["", "a b", "a\nb", "a\0b", "é", &"x".repeat(513)] {
            assert!(!valid_key(invalid));
        }
    }

    #[test]
    fn scope_tracks_provider_and_exact_tenant() {
        let base = "https://example.org/Team/v1";
        let scope = account(Adapter::OpenAi, base).unwrap();
        assert_eq!(
            scope,
            account(Adapter::OpenAi, "https://EXAMPLE.org:443/Team/v1/").unwrap()
        );
        for other in [
            "https://example.org/team/v1",
            "https://example.org/Team/v2",
            "https://example.org:8443/Team/v1",
            "https://other.example.org/Team/v1",
        ] {
            assert_ne!(scope, account(Adapter::OpenAi, other).unwrap());
        }
        assert_ne!(scope, account(Adapter::Gemini, base).unwrap());
        assert_ne!(scope, account(Adapter::Anthropic, base).unwrap());
        assert!(account(Adapter::OpenAi, "https://user@example.org/v1").is_err());
        assert!(account(Adapter::OpenAi, "http://example.org/v1").is_err());
    }

    #[test]
    fn only_a_missing_entry_counts_as_absent() {
        assert_eq!(optional(Ok(42)), Ok(Some(42)));
        assert_eq!(optional::<()>(Err(Error::NoEntry)), Ok(None));
        for failure in [Error::Ambiguous, Error::Timeout, Error::Unavailable] {
            assert!(optional::<()>(Err(failure)).is_err());
        }
    }
}
