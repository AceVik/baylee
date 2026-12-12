//! Encrypted chat vaults and transient in-memory storage.

use std::collections::BTreeMap;
use std::sync::Mutex;

use baylee_seal::DeviceSecrets;
use baylee_seal::b64::url;
use zeroize::Zeroizing;

pub mod password;

/// The credential store's service name for chat keys.
pub const SERVICE: &str = "baylee-chat";

/// One device's entry in a store.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SecretSlot {
    /// Always [`SERVICE`].
    pub service: &'static str,
    /// `{tag}@{host[:port]}`.
    pub account: String,
    /// Full context for modern stores; `account` retains the legacy OS entry.
    binding: Option<password::Scope>,
}

impl SecretSlot {
    /// The entry for the account `tag` on the gateway at `gateway` (a base
    /// URL; its scheme and path are not part of the entry). The live gateway
    /// is named by the address its keys are bound to (`gateway_list::keyed`).
    #[must_use]
    pub fn new(tag: &str, gateway: &str) -> Self {
        let gateway = crate::lobby::gateway_list::keyed(gateway.trim());
        Self {
            service: SERVICE,
            account: format!("{tag}@{}", host_of(gateway)),
            binding: password::Scope::new(tag, gateway).ok(),
        }
    }
}

/// `host[:port]` of a base URL, lower case.
fn host_of(gateway: &str) -> String {
    let rest = gateway
        .trim()
        .split_once("://")
        .map_or(gateway.trim(), |(_, rest)| rest);
    rest.split(['/', '?', '#'])
        .next()
        .unwrap_or_default()
        .rsplit('@')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
}

/// Where the keys are kept, which the notice says (§11.8).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KeyHome {
    /// Not known yet (the store was not opened).
    #[default]
    Unknown,
    /// Authenticated ciphertext protected by the account password.
    Password,
    /// Client-encrypted central account archive; each installation has its own active identity.
    Central,
    /// Memory only (tests, or a platform with neither).
    Memory,
}

/// A place secrets are kept. Implementations never log a value.
pub trait SecretStore: Send + Sync {
    /// Where this store keeps them.
    fn home(&self) -> KeyHome;

    /// The value in `slot`, if any.
    ///
    /// # Errors
    ///
    /// A sentence when the store can't be read; never a secret.
    fn load(&self, slot: &SecretSlot) -> Result<Option<String>, String>;

    /// Keeps `value` in `slot`, replacing what was there.
    ///
    /// # Errors
    ///
    /// A sentence when it can't be written.
    fn store(&self, slot: &SecretSlot, value: &str) -> Result<(), String>;

    /// Removes `slot`; nothing there is not an error.
    ///
    /// # Errors
    ///
    /// A sentence when it can't be removed.
    fn forget(&self, slot: &SecretSlot) -> Result<(), String>;
}

/// The secrets as a store keeps them: base64url of the 96 bytes.
#[must_use]
pub fn encode_secrets(secrets: &DeviceSecrets) -> Zeroizing<String> {
    Zeroizing::new(url::encode(&secrets.to_bytes()[..]))
}

/// The secrets from a store's value; `None` for anything else.
#[must_use]
pub fn decode_secrets(value: &str) -> Option<DeviceSecrets> {
    let value = value.trim();
    if value.len() != 128 {
        return None;
    }
    let bytes = Zeroizing::new(url::decode(value).ok()?);
    let array: &[u8; baylee_seal::SECRETS_LEN] = bytes.as_slice().try_into().ok()?;
    Some(DeviceSecrets::from_bytes(array))
}

/// A store in memory, for tests and for C's fake transport.
#[derive(Default)]
pub struct MemorySecrets {
    values: Mutex<BTreeMap<SecretSlot, Zeroizing<String>>>,
}

impl MemorySecrets {
    /// An empty store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl SecretStore for MemorySecrets {
    fn home(&self) -> KeyHome {
        KeyHome::Memory
    }

    fn load(&self, slot: &SecretSlot) -> Result<Option<String>, String> {
        let values = self
            .values
            .lock()
            .map_err(|_| "the store is poisoned".to_string())?;
        Ok(values.get(slot).map(|v| v.to_string()))
    }

    fn store(&self, slot: &SecretSlot, value: &str) -> Result<(), String> {
        let mut values = self
            .values
            .lock()
            .map_err(|_| "the store is poisoned".to_string())?;
        values.insert(slot.clone(), Zeroizing::new(value.to_string()));
        Ok(())
    }

    fn forget(&self, slot: &SecretSlot) -> Result<(), String> {
        let mut values = self
            .values
            .lock()
            .map_err(|_| "the store is poisoned".to_string())?;
        values.remove(slot);
        Ok(())
    }
}
