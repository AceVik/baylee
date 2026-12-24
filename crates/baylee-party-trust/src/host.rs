//! The host's half: the party's key, its TLS settings and the lock the code
//! opens. All of it lives in memory for one party and is never written down.

use crate::knock::{Door, context};
use crate::tls::{Line, provider};
use crate::{HostId, JoinCode, TrustError};
use central_crypto::Context;
use central_crypto::opaque::Enrollment;
use central_crypto::opaque::server::{Attempt, Record, ServerKeys};
use rustls::ServerConfig;
use rustls::pki_types::{CertificateDer, PrivatePkcs8KeyDer};
use rustls::server::{AlwaysResolvesServerRawPublicKeys, NoServerSessionStorage};
use rustls::sign::CertifiedKey;
use std::fmt;
use std::sync::Arc;
use zeroize::Zeroizing;

/// What stands before the 32 random bytes of an Ed25519 key in PKCS#8 (RFC 8410
/// section 7). Written here, because nobody else's way to make one wipes it.
const PKCS8: [u8; 16] = [
    0x30, 0x2e, 2, 1, 0, 0x30, 5, 6, 3, 0x2b, 0x65, 0x70, 4, 0x22, 4, 0x20,
];

const SEED: usize = 32;

/// The key of one party, made when it opens and gone when it ends.
pub struct HostKey {
    certified: Arc<CertifiedKey>,
    id: HostId,
}

impl HostKey {
    /// A fresh key.
    ///
    /// # Errors
    /// [`TrustError::NoKey`] when the operating system gives no randomness.
    pub fn generate() -> Result<Self, TrustError> {
        let mut document = Zeroizing::new([0; PKCS8.len() + SEED]);
        let (head, seed) = document.split_at_mut(PKCS8.len());
        head.copy_from_slice(&PKCS8);
        getrandom::fill(seed).map_err(|_| TrustError::NoKey)?;
        let private = PrivatePkcs8KeyDer::from(&document[..]);
        let signing =
            rustls::crypto::ring::sign::any_eddsa_type(&private).map_err(|_| TrustError::NoKey)?;
        let public = signing.public_key().ok_or(TrustError::NoKey)?;
        let id = HostId::of_key(&public)?;
        let shown = CertificateDer::from(public.as_ref().to_vec());
        Ok(Self {
            certified: Arc::new(CertifiedKey::new(vec![shown], signing)),
            id,
        })
    }

    /// Who this host is.
    #[must_use]
    pub const fn id(&self) -> HostId {
        self.id
    }

    /// The host's TLS settings: this key, TLS 1.3, our two lines, no resuming.
    ///
    /// # Panics
    /// Never: the provider supports TLS 1.3, which a test holds.
    #[must_use]
    pub fn server_config(&self) -> Arc<ServerConfig> {
        let resolver = AlwaysResolvesServerRawPublicKeys::new(self.certified.clone());
        let mut config = ServerConfig::builder_with_provider(provider())
            .with_protocol_versions(&[&rustls::version::TLS13])
            .expect("ring supports TLS 1.3")
            .with_no_client_auth()
            .with_cert_resolver(Arc::new(resolver));
        config.alpn_protocols = [Line::Door, Line::Party]
            .map(|line| line.name().to_vec())
            .to_vec();
        config.session_storage = Arc::new(NoServerSessionStorage {});
        config.send_tls13_tickets = 0;
        config.max_early_data_size = 0;
        Arc::new(config)
    }
}

impl fmt::Debug for HostKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "HostKey({:?})", self.id)
    }
}

/// What the code opens. It holds a record of the code, not the code.
///
/// It counts nothing: how often it may be tried is the party program's to say.
pub struct CodeLock {
    keys: ServerKeys,
    record: Record,
    context: Context,
}

impl CodeLock {
    /// The lock `code` opens at this door of this host.
    ///
    /// Slow on purpose (Argon2id, 64 MiB): call it on a blocking thread, once
    /// per code. A guest's attempt costs the host none of that.
    ///
    /// # Errors
    /// [`TrustError::NoKey`] when the operating system gives no randomness,
    /// [`TrustError::Malformed`] for a door no party has.
    pub fn new(code: &JoinCode, host: &HostKey, door: Door) -> Result<Self, TrustError> {
        let context = context(host.id, door)?;
        let keys = ServerKeys::generate();
        let (enrollment, request) =
            Enrollment::start(code.digits().to_string(), context).map_err(|_| TrustError::NoKey)?;
        let response = keys
            .enrollment_response(context, &request)
            .map_err(|_| TrustError::NoKey)?;
        let upload = enrollment
            .finish(&response)
            .map_err(|_| TrustError::NoKey)?
            .upload;
        let record = ServerKeys::enrollment_record(&upload).map_err(|_| TrustError::NoKey)?;
        Ok(Self {
            keys,
            record,
            context,
        })
    }

    /// Answers a knock. The answer shows nobody whether their code is right.
    ///
    /// # Errors
    /// [`TrustError::Malformed`] for anything but a knock.
    pub fn answer(&self, knock: &[u8]) -> Result<(Pending, Vec<u8>), TrustError> {
        self.keys
            .start_login(self.context, Some(&self.record), knock)
            .map(|(attempt, answer)| (Pending(attempt), answer))
            .map_err(|_| TrustError::Malformed)
    }
}

/// An answered knock that waits for its proof. Good for one try.
pub struct Pending(Attempt);

impl Pending {
    /// Lets the guest in if the proof is right.
    ///
    /// # Errors
    /// [`TrustError::Refused`] otherwise.
    pub fn admit(self, proof: &[u8]) -> Result<(), TrustError> {
        self.0.finish(proof).map_err(|_| TrustError::Refused)
    }
}
