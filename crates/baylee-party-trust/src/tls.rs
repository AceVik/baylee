//! TLS 1.3 with the host's bare public key (RFC 7250), both ends.
//!
//! No certificate, no name and no authority: the key itself is what is
//! checked. Sessions are never resumed, so every connection presents the key
//! again, and nothing is sent before the handshake is done.

use crate::{HostId, TrustError};
use rustls::client::Resumption;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{
    CryptoProvider, WebPkiSupportedAlgorithms, verify_tls13_signature_with_raw_key,
};
use rustls::pki_types::{CertificateDer, ServerName, SubjectPublicKeyInfoDer, UnixTime};
use rustls::{
    CertificateError, ClientConfig, ClientConnection, DigitallySignedStruct, Error, SignatureScheme,
};
use std::sync::Arc;
use subtle::ConstantTimeEq;

/// What a connection is for. The handshake settles it, so the host knows before
/// it reads a single byte of the session which of its two readers it needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    /// The code exchange, with a host that is not proven yet: a few messages of
    /// fixed length and nothing else.
    Door,
    /// The party and its tables, for people the host has let in.
    Party,
}

impl Line {
    /// Its name in the handshake (ALPN).
    pub(crate) const fn name(self) -> &'static [u8] {
        match self {
            Self::Door => b"baylee-door/1",
            Self::Party => b"baylee-party/1",
        }
    }

    /// The line a finished handshake agreed on; `None` for a peer that named
    /// none, which is no guest of ours.
    #[must_use]
    pub fn agreed(name: Option<&[u8]>) -> Option<Self> {
        [Self::Door, Self::Party]
            .into_iter()
            .find(|line| name == Some(line.name()))
    }
}

/// The cryptography both ends run on.
pub(crate) fn provider() -> Arc<CryptoProvider> {
    #[expect(
        deprecated,
        reason = "ring has no post-quantum key exchange; it stays until the owner decides on aws-lc-rs"
    )]
    Arc::new(rustls::crypto::ring::default_provider())
}

/// Which host a connection may end at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Expect {
    /// Whoever answers.
    AnyHost,
    /// The host the code was proven to, and no other.
    Only(HostId),
}

/// The name a connection asks for. The host has none and the handshake sends
/// none; rustls wants one to be there.
///
/// # Panics
/// Never: the name is fixed and valid.
#[must_use]
pub fn server_name() -> ServerName<'static> {
    ServerName::try_from("party.invalid").expect("a fixed valid name")
}

/// The guest's settings for the code exchange. Whoever answers may answer: the
/// connection proves only that the other side holds the key it presents, and
/// all that can be spoken on it is the exchange.
#[must_use]
pub fn to_the_door() -> Arc<ClientConfig> {
    client_config(Expect::AnyHost, Line::Door)
}

/// The guest's settings for the party itself: this host, or no connection.
#[must_use]
pub fn to_the_party(host: HostId) -> Arc<ClientConfig> {
    client_config(Expect::Only(host), Line::Party)
}

fn client_config(expect: Expect, line: Line) -> Arc<ClientConfig> {
    let provider = provider();
    let verifier = RawKey {
        expect,
        algorithms: provider.signature_verification_algorithms,
    };
    let mut config = ClientConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .expect("ring supports TLS 1.3")
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(verifier))
        .with_no_client_auth();
    config.alpn_protocols = vec![line.name().to_vec()];
    config.resumption = Resumption::disabled();
    config.enable_sni = false;
    config.enable_early_data = false;
    Arc::new(config)
}

/// The host at the other end of a finished handshake.
///
/// # Errors
/// [`TrustError::Malformed`] before the handshake is done.
pub fn presented(connection: &ClientConnection) -> Result<HostId, TrustError> {
    match connection.peer_certificates() {
        Some([key]) if !connection.is_handshaking() => HostId::of_key(key),
        _ => Err(TrustError::Malformed),
    }
}

/// Checks the bare key a host presents.
#[derive(Debug)]
struct RawKey {
    expect: Expect,
    algorithms: WebPkiSupportedAlgorithms,
}

impl ServerCertVerifier for RawKey {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, Error> {
        let presented = HostId::of_key(end_entity)
            .map_err(|_| Error::InvalidCertificate(CertificateError::BadEncoding))?;
        let accepted = intermediates.is_empty()
            && match self.expect {
                Expect::AnyHost => true,
                Expect::Only(host) => bool::from(presented.as_bytes().ct_eq(host.as_bytes())),
            };
        if accepted {
            Ok(ServerCertVerified::assertion())
        } else {
            Err(Error::InvalidCertificate(
                CertificateError::ApplicationVerificationFailure,
            ))
        }
    }

    fn verify_tls12_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        Err(Error::InvalidCertificate(
            CertificateError::ApplicationVerificationFailure,
        ))
    }

    /// The one check that ties the key to the machine at the other end: it
    /// signed this handshake.
    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        verify_tls13_signature_with_raw_key(
            message,
            &SubjectPublicKeyInfoDer::from(cert.as_ref()),
            dss,
            &self.algorithms,
        )
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        vec![SignatureScheme::ED25519]
    }

    fn requires_raw_public_keys(&self) -> bool {
        true
    }
}
