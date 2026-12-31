//! Versioned encrypted account document. Device geometry and guest bearer tokens never migrate here.
use crate::Error;
use serde::{Deserialize, Serialize};

/// What a sign-in was doing. These labels carry no input or server reply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignInStep {
    /// Open the local account worker.
    Start,
    /// Find where to sign in.
    Discover,
    /// Check the submitted credentials.
    Authenticate,
    /// Transfer the old gateway account.
    Migrate,
    /// Read and validate the personal document.
    Restore,
    /// Acknowledge a successful restore.
    Confirm,
    /// Ask whether the terms are current.
    Terms,
}

/// Personal metadata stored only inside Central's client-encrypted document.
#[derive(Serialize, Deserialize)]
pub struct AccountData {
    /// Additions to this version made by a newer client. Keep these
    /// opaque even when editing the fields this client understands.
    #[serde(flatten)]
    pub(crate) extra: serde_json::Map<String, serde_json::Value>,
    /// Exact application format version; unsupported versions must not be overwritten.
    pub version: u32,
    /// Account-owned saved gateway origins, shown only after successful authentication.
    pub gateways: Vec<String>,
    /// Existing account preferences, preserved including fields unknown to this client.
    pub preferences: serde_json::Value,
    /// Provenance and retained content from the explicitly authorized legacy migration.
    pub legacy: Option<LegacyData>,
    /// Account-encrypted logical chat identities and known installations; old documents start empty.
    #[serde(default)]
    pub chat: crate::chat::ChatArchive,
    /// Authenticated immutable root of the operational private deck library.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deck_library: Option<crate::decks::LibraryRef>,
}

/// Source-preserving legacy backup. Password hashes and session credentials are excluded.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LegacyData {
    /// Exact source snapshot successfully encrypted before linking.
    pub digest: [u8; 32],
    /// Cutover has been acknowledged; false is resumable with central capabilities only.
    pub complete: bool,
    /// Fixed migration gateway, or the explicit loopback synthetic fixture.
    pub gateway: String,
    /// Original immutable gateway account identifier.
    pub account_id: String,
    /// Private canonical username returned only after legacy password verification.
    pub username: String,
    /// Full owned-deck export, including its original identifiers and version history.
    pub decks: serde_json::Value,
    /// Source manifest for an export fetched in authenticated, bounded pages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paged: Option<central_api::legacy::ArchiveManifest>,
    /// Verified hash of the fully restored paged source, retained across a lost close reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub restored_digest: Option<[u8; 32]>,
    /// Digest of the verified immutable deck root used to finish a paged cutover.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub restored_root: Option<[u8; 32]>,
}

impl AccountData {
    /// The document of a session that restores none: an AI runner's, whose
    /// account has no master key to open its document with (baylee-central
    /// `central:docs/play/ai-players.md` §2). Nothing in it is ever
    /// written back.
    #[must_use]
    pub fn unrestored() -> Self {
        Self {
            extra: serde_json::Map::new(),
            version: 1,
            gateways: Vec::new(),
            preferences: serde_json::Value::Object(serde_json::Map::new()),
            legacy: None,
            chat: crate::chat::ChatArchive::default(),
            deck_library: None,
        }
    }

    /// Parse and validate a restored document without substituting local defaults on failure.
    ///
    /// # Errors
    /// Rejects unknown schemas, oversized or malformed data and unsafe saved URLs.
    pub fn read(bytes: &[u8]) -> Result<Self, Error> {
        let value: Self = central_api::decode(bytes)?;
        value.validate()?;
        Ok(value)
    }

    /// Serialize a validated document for client-side encryption.
    ///
    /// # Errors
    /// Rejects invalid or oversized application data.
    pub fn write(&self) -> Result<zeroize::Zeroizing<Vec<u8>>, Error> {
        self.validate()?;
        central_api::encode(self).map(zeroize::Zeroizing::new)
    }

    fn validate(&self) -> Result<(), Error> {
        self.chat.validate()?;
        if let Some(root) = &self.deck_library {
            root.validate()?;
        }
        if self.version != 1 || self.gateways.len() > 128 || !self.preferences.is_object() {
            return Err(Error::Rejected);
        }
        let mut seen = std::collections::BTreeSet::new();
        for gateway in &self.gateways {
            if gateway.len() > 2048 || !seen.insert(gateway) {
                return Err(Error::Rejected);
            }
            let url = url::Url::parse(gateway).map_err(|_| Error::Rejected)?;
            if !matches!(url.scheme(), "http" | "https")
                || url.host_str().is_none()
                || !url.username().is_empty()
                || url.password().is_some()
                || url.query().is_some()
                || url.fragment().is_some()
            {
                return Err(Error::Rejected);
            }
        }
        if let Some(legacy) = &self.legacy {
            if let Some(manifest) = legacy.paged {
                if !manifest.valid()
                    || legacy
                        .decks
                        .as_array()
                        .is_none_or(|decks| !decks.is_empty())
                    || legacy.restored_digest.is_some_and(|digest| {
                        central_api::legacy::source_generation(
                            &legacy.account_id,
                            digest,
                            manifest.bytes,
                        ) != manifest.generation
                    })
                    || legacy.restored_digest.is_some() != legacy.restored_root.is_some()
                    || (legacy.complete
                        && (legacy.restored_digest.is_none() || self.deck_library.is_none()))
                {
                    return Err(Error::Rejected);
                }
            } else if legacy.restored_digest.is_some() || legacy.restored_root.is_some() {
                return Err(Error::Rejected);
            }
            if legacy.account_id.is_empty()
                || legacy.account_id.len() > 64
                || legacy.username.len() > 96
                || !legacy.decks.is_array()
            {
                return Err(Error::Rejected);
            }
            if legacy.gateway != central_api::LEGACY_ORIGIN
                && crate::Endpoint::development(&legacy.gateway).is_err()
            {
                return Err(Error::Rejected);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restores_gateways_and_unknown_preference_keys_without_using_device_defaults() {
        let original = AccountData {
            extra: serde_json::Map::new(),
            version: 1,
            gateways: vec![central_api::LEGACY_ORIGIN.into()],
            preferences: serde_json::json!({"future_setting": {"value": 3}}),
            legacy: None,
            chat: crate::chat::ChatArchive::default(),
            deck_library: None,
        };
        let restored = AccountData::read(&original.write().unwrap()).unwrap();
        assert_eq!(restored.gateways, original.gateways);
        assert_eq!(restored.preferences, original.preferences);
        for invalid in [b"{}".as_slice(), br#"{"version":2,"gateways":[],"preferences":{},"legacy":null}"#,
            br#"{"version":1,"gateways":["https://secret@host.invalid"],"preferences":{},"legacy":null}"#] {
            assert!(AccountData::read(invalid).is_err());
        }
    }

    /// The document the website seals at registration (baylee-central
    /// `central:docs/accounts/web-accounts.md` §"The initial account
    /// document"), byte for byte: a freshly registered account restores it,
    /// lists the official gateway and starts from default preferences.
    #[test]
    fn the_website_s_initial_document_restores() {
        let sealed = br#"{"version":1,"gateways":["https://baylee.acevik.de"],"preferences":{},"legacy":null,"chat":{"devices":[],"installations":[]}}"#;
        let data = AccountData::read(sealed).unwrap();
        assert_eq!(data.gateways, vec![central_api::LEGACY_ORIGIN.to_string()]);
        assert!(data.legacy.is_none());
        assert_eq!(data.preferences, serde_json::json!({}));
        assert_eq!(data.write().unwrap().as_slice(), sealed.as_slice());
    }
}
