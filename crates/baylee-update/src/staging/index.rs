//! A signed inventory, shared by the builder, the first install and the updater.
//! The signature covers the compact JSON of the typed fields in declaration order.
//! There is no address, channel or public key in the document.
use crate::sign::{self, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use std::io;

/// The builder's desktop target.
pub const LINUX: &str = "x86_64-unknown-linux-gnu";
/// Apple Silicon.
pub const MAC: &str = "aarch64-apple-darwin";
const PREFIX: &str = "0.0.0-staging.";
const HARNESS: &str = ".dev-control";

/// The installed build selects its feed, including on the first install.
#[must_use]
pub fn index_name(harness: bool) -> &'static str {
    if harness {
        "index-harness.json"
    } else {
        "index.json"
    }
}

/// A staging build orders by its number alone, even across a source downgrade.
#[must_use]
pub fn version(number: u64, harness: bool) -> String {
    format!("{PREFIX}{number}{}", if harness { HARNESS } else { "" })
}

/// The build number and whether this package has dev-control.
#[must_use]
pub fn build(text: &str) -> Option<(u64, bool)> {
    let rest = text.strip_prefix(PREFIX)?;
    let number = rest.strip_suffix(HARNESS).unwrap_or(rest).parse().ok()?;
    let harness = rest.ends_with(HARNESS);
    (version(number, harness) == text).then_some((number, harness))
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid staging index")
}

/// A public key supplied out of band. A release key is never a staging key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pin(VerifyingKey);

impl Pin {
    /// # Errors
    /// Malformed, weak and release keys are refused.
    pub fn parse(text: &str) -> io::Result<Self> {
        let key = sign::public_key(text).map_err(io::Error::other)?;
        if key.is_weak() || sign::trusted_keys().contains(&key) {
            return Err(io::Error::other("not a staging public key"));
        }
        Ok(Self(key))
    }

    /// The public line printed by the builder.
    #[must_use]
    pub fn text(self) -> String {
        sign::public_text(&self.0)
    }

    pub(crate) fn key(self) -> VerifyingKey {
        self.0
    }

    /// # Errors
    /// Only a whole, strictly signed inventory of known targets is accepted.
    pub fn verify(self, bytes: &[u8]) -> io::Result<Index> {
        let signed: Signed = serde_json::from_slice(bytes).map_err(io::Error::other)?;
        let message = signed.index.message()?;
        sign::verify(&message, signed.signature.as_bytes(), &[self.0]).map_err(io::Error::other)?;
        signed.index.validate()?;
        Ok(signed.index)
    }

    /// # Errors
    /// Even a valid signature must name the requested kind of build.
    pub fn verify_for(self, bytes: &[u8], harness: bool) -> io::Result<Index> {
        let index = self.verify(bytes)?;
        if build(&index.version).is_none_or(|(_, dev)| dev != harness) {
            return Err(io::Error::other("wrong staging index for this build"));
        }
        Ok(index)
    }
}

/// A signed document served on the staging website.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Signed {
    index: Index,
    signature: String,
}

/// One publication and the packages available from it.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Index {
    /// The highest build in this publication.
    pub version: String,
    /// Full git revision of the desktop source.
    pub commit: String,
    /// Seconds since the Unix epoch. An undated inventory keeps its original
    /// signed bytes and cannot establish freshness.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub published_at: Option<u64>,
    /// At most one archive per desktop target.
    pub packages: Vec<Package>,
}

/// One signed archive in the index.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Package {
    /// Exact Cargo triple.
    pub target: String,
    /// Adding another target need not rebuild the first one.
    pub version: String,
    /// One path component, also the signed archive root without its extension.
    pub file: String,
    /// Byte length.
    pub size: u64,
    /// Hex digest.
    pub sha256: String,
    /// Ed25519 over the whole file, in base64.
    pub signature: String,
}

impl Package {
    /// The only file name a version and target may use.
    #[must_use]
    pub fn name(version: &str, target: &str) -> String {
        let ext = if target == MAC { "zip" } else { "tar.gz" };
        format!("baylee-staging-{version}-{target}.{ext}")
    }

    /// The builder signs the exact bytes that will go on the website.
    #[must_use]
    pub fn sign(version: &str, target: &str, bytes: &[u8], key: &SigningKey) -> Self {
        Self {
            target: target.into(),
            version: version.into(),
            file: Self::name(version, target),
            size: u64::try_from(bytes.len()).unwrap_or(u64::MAX),
            sha256: sign::hex_of(&Sha256::digest(bytes)),
            signature: sign::sign(key, bytes).trim().into(),
        }
    }
}

impl Index {
    pub(crate) fn old_at(&self, now: u64) -> bool {
        self.published_at
            .is_none_or(|at| now.saturating_sub(at) > 30 * 86_400)
    }

    fn message(&self) -> io::Result<Vec<u8>> {
        let mut bytes = b"baylee-staging-client-v1\n".to_vec();
        serde_json::to_writer(&mut bytes, self)?;
        Ok(bytes)
    }

    /// The exact target or none. There are no fallback architectures here.
    #[must_use]
    pub fn package(&self, target: &str) -> Option<&Package> {
        self.packages.iter().find(|p| p.target == target)
    }

    fn validate(&self) -> io::Result<()> {
        let (number, harness) = build(&self.version).ok_or_else(invalid)?;
        let hex = |s: &str, n| s.len() == n && s.bytes().all(|b| b.is_ascii_hexdigit());
        if !hex(&self.commit, 40) || !(1..=2).contains(&self.packages.len()) {
            return Err(invalid());
        }
        for (i, p) in self.packages.iter().enumerate() {
            let (n, dev) = build(&p.version).ok_or_else(invalid)?;
            if n == 0
                || n > number
                || dev != harness
                || !matches!(p.target.as_str(), LINUX | MAC)
                || self.packages[..i]
                    .iter()
                    .any(|other| other.target == p.target)
                || p.file != Package::name(&p.version, &p.target)
                || !(1..=4_294_967_296).contains(&p.size)
                || !hex(&p.sha256, 64)
                || sign::parse_signature(p.signature.as_bytes()).is_err()
            {
                return Err(invalid());
            }
        }
        Ok(())
    }

    /// # Errors
    /// An invalid inventory or a release key never gets a signature.
    pub fn sign(self, key: &SigningKey) -> io::Result<Signed> {
        Pin::parse(&sign::public_text(&key.verifying_key()))?;
        self.validate()?;
        let signature = sign::sign(key, &self.message()?).trim().into();
        Ok(Signed {
            index: self,
            signature,
        })
    }
}

#[test]
fn a_signature_binds_the_feed_and_the_publication_time() -> io::Result<()> {
    let key = SigningKey::from_bytes(&[33; 32]);
    let pin = Pin::parse(&sign::public_text(&key.verifying_key()))?;
    for harness in [false, true] {
        let version = version(3, harness);
        let index = Index {
            packages: vec![Package::sign(&version, LINUX, b"fixture", &key)],
            version,
            commit: "a".repeat(40),
            published_at: Some(1),
        };
        assert!(!index.old_at(1 + 30 * 86_400));
        assert!(index.old_at(2 + 30 * 86_400));
        let mut signed = index.sign(&key)?;
        let bytes = serde_json::to_vec(&signed)?;
        pin.verify_for(&bytes, harness)?;
        assert!(pin.verify_for(&bytes, !harness).is_err());
        for date in [None, Some(99)] {
            signed.index.published_at = date;
            assert!(pin.verify(&serde_json::to_vec(&signed)?).is_err());
        }
    }
    Ok(())
}
