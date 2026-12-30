//! Until when this gateway's certificate holds, seen from outside: once a day the
//! gateway dials its own address (`BAYLEE_PUBLIC_URL`), shakes hands as a player's
//! client does and hangs up. No other address is dialled, no redirect followed,
//! nothing sent or read behind the handshake, and nothing kept but the day.
//!
//! No certificate is read here. When it ends is what `rustls` says it refuses it
//! with at a moment far ahead, which is also how a certificate further up the
//! chain that ends sooner is found.

use std::sync::Arc;
use std::time::Duration;

use parking_lot::Mutex;
use tokio_rustls::TlsConnector;
use tokio_rustls::rustls::client::WebPkiServerVerifier;
use tokio_rustls::rustls::client::danger::{
    HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier,
};
use tokio_rustls::rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use tokio_rustls::rustls::{
    CertificateError, ClientConfig, DigitallySignedStruct, Error, RootCertStore, SignatureScheme,
    crypto,
};

/// How long dialling and shaking hands may take, each.
const PATIENCE: Duration = Duration::from_secs(10);
/// A hundred years: later than any certificate ends.
const FAR: Duration = Duration::from_hours(100 * 365 * 24);
/// A chain is never longer than this.
const CHAIN: usize = 8;

/// How a client that shakes hands with this gateway fares.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Verdict {
    /// It accepts the certificate.
    Good,
    /// The certificate is over.
    Over,
    /// It is for another name.
    Name,
    /// Nobody the client trusts vouches for it, or it is refused otherwise.
    Refused,
    /// Nobody answered at the address, or not with TLS.
    Unreachable,
}

/// What the last look at the certificate found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Certificate {
    /// How a client fares.
    pub verdict: Verdict,
    /// When it ends, or the first of those it leans on, in Unix seconds.
    pub until: Option<u64>,
    /// When it was looked at, in Unix seconds.
    pub at: u64,
}

/// The host and port of `address`, where that is an `https` address; there is no
/// certificate to look at behind any other.
pub fn host_of(address: &str) -> Option<(String, u16)> {
    let url = url::Url::parse(address.trim()).ok()?;
    if url.scheme() != "https" {
        return None;
    }
    let host = url.host_str()?;
    let host = host.trim_start_matches('[').trim_end_matches(']');
    Some((host.to_owned(), url.port_or_known_default()?))
}

/// Shakes hands with `host` as a player's client does.
pub async fn look((host, port): &(String, u16), at: u64) -> Certificate {
    let mut found = Certificate {
        verdict: Verdict::Unreachable,
        until: None,
        at,
    };
    let Ok(name) = ServerName::try_from(host.clone()) else {
        return found;
    };
    let dial = tokio::net::TcpStream::connect((host.as_str(), *port));
    let Ok(Ok(stream)) = tokio::time::timeout(PATIENCE, dial).await else {
        return found;
    };
    let Some(noting) = Noting::who_trusts(known_roots()) else {
        return found;
    };
    let seen = Arc::clone(&noting.seen);
    let Some(config) = noting.config() else {
        return found;
    };
    let shake = TlsConnector::from(Arc::new(config)).connect(name, stream);
    // What came of it is what the certificate was judged; one that was never
    // shown leaves the address unreachable.
    let _ = tokio::time::timeout(PATIENCE, shake).await;
    if let Some((verdict, until)) = *seen.lock() {
        found.verdict = verdict;
        found.until = until;
    }
    found
}

/// The cryptography a player's client shakes hands with.
fn provider() -> Arc<crypto::CryptoProvider> {
    #[expect(
        deprecated,
        reason = "ring has no post-quantum key exchange; it stays until the owner decides on aws-lc-rs"
    )]
    Arc::new(crypto::ring::default_provider())
}

/// Those a player's client trusts.
fn known_roots() -> RootCertStore {
    RootCertStore {
        roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
    }
}

/// The usual judge of a server's certificate, and what it saw.
#[derive(Debug)]
struct Noting {
    judge: Arc<WebPkiServerVerifier>,
    seen: Arc<Mutex<Option<Seen>>>,
}

/// How a certificate was judged, and when the first of its chain ends.
type Seen = (Verdict, Option<u64>);

impl ServerCertVerifier for Noting {
    fn verify_server_cert(
        &self,
        end: &CertificateDer<'_>,
        chain: &[CertificateDer<'_>],
        name: &ServerName<'_>,
        ocsp: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, Error> {
        let judged = self.judge.verify_server_cert(end, chain, name, ocsp, now);
        let verdict = match &judged {
            Ok(_) => Verdict::Good,
            Err(Error::InvalidCertificate(
                CertificateError::Expired | CertificateError::ExpiredContext { .. },
            )) => Verdict::Over,
            Err(Error::InvalidCertificate(
                CertificateError::NotValidForName | CertificateError::NotValidForNameContext { .. },
            )) => Verdict::Name,
            Err(_) => Verdict::Refused,
        };
        *self.seen.lock() = Some((verdict, self.ends(end, chain, name, now)));
        judged
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        self.judge.verify_tls12_signature(message, cert, dss)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        self.judge.verify_tls13_signature(message, cert, dss)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.judge.supported_verify_schemes()
    }
}

impl Noting {
    /// One who trusts `roots`.
    fn who_trusts(roots: RootCertStore) -> Option<Self> {
        let judge = WebPkiServerVerifier::builder_with_provider(Arc::new(roots), provider())
            .build()
            .ok()?;
        Some(Self {
            judge,
            seen: Arc::default(),
        })
    }

    /// The settings of a client whose servers this one judges.
    fn config(self) -> Option<ClientConfig> {
        let config = ClientConfig::builder_with_provider(provider())
            .with_safe_default_protocol_versions()
            .ok()?
            // Not a looser judge: this one asks the usual one and does as it says.
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(self))
            .with_no_client_auth();
        Some(config)
    }

    /// When the first certificate of the chain ends: asked at a moment far ahead,
    /// the judge names the end of one, and asked again at that end, of another
    /// that is over by then.
    fn ends(
        &self,
        end: &CertificateDer<'_>,
        chain: &[CertificateDer<'_>],
        name: &ServerName<'_>,
        now: UnixTime,
    ) -> Option<u64> {
        let mut asked = UnixTime::since_unix_epoch(Duration::from_secs(now.as_secs()) + FAR);
        let mut first = None;
        for _ in 0..CHAIN {
            let judged = self.judge.verify_server_cert(end, chain, name, &[], asked);
            let Err(Error::InvalidCertificate(CertificateError::ExpiredContext {
                not_after, ..
            })) = judged
            else {
                break;
            };
            if first.is_some_and(|first| not_after.as_secs() >= first) {
                break;
            }
            first = Some(not_after.as_secs());
            asked = not_after;
        }
        first
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine as _;

    /// Made up for this test, with no key kept: a root, one below it that ends
    /// in 2110, and three for `gateway.example`.
    const ROOT: &str = "MIIBVDCB+6ADAgECAhQb+6Pc9LxGd+TNUuiq1lUzYjNKJTAKBggqhkjOPQQDAjAXMRUwEwYDVQQDDAxNYWRlLXVw\
        IHJvb3QwIBcNMjYxMjI5MDkyMTA5WhgPMjEzNjA3MDUwOTIxMDlaMBcxFTATBgNVBAMMDE1hZGUtdXAgcm9vdDBZ\
        MBMGByqGSM49AgEGCCqGSM49AwEHA0IABBg4jceECRtQCa6RVRQdhAuoB2rfaukM/sUnVVL4o4SwtmLjupDVk9Ai\
        6lr5N37XMQTL5ByLXP2USJ51arMPFKKjIzAhMA8GA1UdEwEB/wQFMAMBAf8wDgYDVR0PAQH/BAQDAgIEMAoGCCqG\
        SM49BAMCA0gAMEUCIHi3OVfTuLnZF4lKEjTxOEKTcXF9v4Spc43ncAsGj+quAiEAtqqt5RyRaCXVG6D7PEhVwvfS\
        rkeH1t9N0oWmy0xEkEw=";
    const MIDDLE: &str = "MIIBQzCB6qADAgECAgECMAoGCCqGSM49BAMCMBcxFTATBgNVBAMMDE1hZGUtdXAgcm9vdDAgFw0yNTAxMDEwMDAw\
        MDBaGA8yMTEwMDEwMTAwMDAwMFowGTEXMBUGA1UEAwwOTWFkZS11cCBtaWRkbGUwWTATBgcqhkjOPQIBBggqhkjO\
        PQMBBwNCAAS34SHTmxle5g0/GxeO5KqVAkohbQuJJZCQWc5i30KG8PsnaAUqd0IwxJLtWqf08wvNFWuEtQNJgzJc\
        OAHqx/U/oyMwITAPBgNVHRMBAf8EBTADAQH/MA4GA1UdDwEB/wQEAwICBDAKBggqhkjOPQQDAgNIADBFAiEAvB3Z\
        kVGE57dcKs8OdXKIq9FHI3xmOTS23viFpjvQg8sCIH6Z2ENuA3KfMhJo7k4VRqdX7ONzeBqvRNEV/N/SOI4n";
    /// By the root, until 2120.
    const GOOD: &str = "MIIBYjCCAQmgAwIBAgIBAzAKBggqhkjOPQQDAjAXMRUwEwYDVQQDDAxNYWRlLXVwIHJvb3QwIBcNMjUwMTAxMDAw\
        MDAwWhgPMjEyMDAxMDEwMDAwMDBaMBoxGDAWBgNVBAMMD2dhdGV3YXkuZXhhbXBsZTBZMBMGByqGSM49AgEGCCqG\
        SM49AwEHA0IABOpknSuGR3bQWAScLCDqspaqBQjQS5TpcvHVvop2yrwj23YC6+HeZ8/6HnWtfveOyOdGCom4egIO\
        woYccySUiqijQTA/MAwGA1UdEwEB/wQCMAAwGgYDVR0RBBMwEYIPZ2F0ZXdheS5leGFtcGxlMBMGA1UdJQQMMAoG\
        CCsGAQUFBwMBMAoGCCqGSM49BAMCA0cAMEQCIAO2sZeyc6OCwpO2QTvG983FShAQnGFrznIM5tVWUmPiAiBTEKLB\
        w0BcF3JieDJi42gXWCX9FL5xyr/R+a7S83NeQw==";
    /// By the middle one, until 2120.
    const THROUGH: &str = "MIIBZTCCAQugAwIBAgIBBDAKBggqhkjOPQQDAjAZMRcwFQYDVQQDDA5NYWRlLXVwIG1pZGRsZTAgFw0yNTAxMDEw\
        MDAwMDBaGA8yMTIwMDEwMTAwMDAwMFowGjEYMBYGA1UEAwwPZ2F0ZXdheS5leGFtcGxlMFkwEwYHKoZIzj0CAQYI\
        KoZIzj0DAQcDQgAE6mSdK4ZHdtBYBJwsIOqylqoFCNBLlOly8dW+inbKvCPbdgLr4d5nz/oeda1+947I50YKibh6\
        Ag7ChhxzJJSKqKNBMD8wDAYDVR0TAQH/BAIwADAaBgNVHREEEzARgg9nYXRld2F5LmV4YW1wbGUwEwYDVR0lBAww\
        CgYIKwYBBQUHAwEwCgYIKoZIzj0EAwIDSAAwRQIhANvOA3xJTW55fAyasACQ9N7SWWg7Kr0IBT7q2WCmJxdyAiBU\
        64YddW8fY7Uxw7Mh/mRLflyqP7E4rzppNtMp2pApIw==";
    /// By the root, until 2026.
    const OVER: &str = "MIIBYTCCAQegAwIBAgIBBTAKBggqhkjOPQQDAjAXMRUwEwYDVQQDDAxNYWRlLXVwIHJvb3QwHhcNMjUwMTAxMDAw\
        MDAwWhcNMjYwMTAxMDAwMDAwWjAaMRgwFgYDVQQDDA9nYXRld2F5LmV4YW1wbGUwWTATBgcqhkjOPQIBBggqhkjO\
        PQMBBwNCAATqZJ0rhkd20FgEnCwg6rKWqgUI0EuU6XLx1b6Kdsq8I9t2Auvh3mfP+h51rX73jsjnRgqJuHoCDsKG\
        HHMklIqoo0EwPzAMBgNVHRMBAf8EAjAAMBoGA1UdEQQTMBGCD2dhdGV3YXkuZXhhbXBsZTATBgNVHSUEDDAKBggr\
        BgEFBQcDATAKBggqhkjOPQQDAgNIADBFAiApp+FxrA33/VAvvgSjsi/aKTKMSwWPK1GkBykLXF3cSQIhAP+1yx63\
        Ou2Eq8vzSPmLxUJkMvegU77Rp8IV1YypbXDw";

    /// 1 January 2027.
    const NOW: u64 = 1_798_761_600;

    fn der(of: &str) -> CertificateDer<'static> {
        base64::engine::general_purpose::STANDARD
            .decode(of)
            .expect("base64")
            .into()
    }

    /// What is noted of `end` shown for `name`.
    fn noted(end: &str, chain: &[&str], name: &str, trusted: bool) -> (Verdict, Option<u64>) {
        let mut roots = known_roots();
        if trusted {
            roots.add(der(ROOT)).expect("a root");
        }
        let noting = Noting::who_trusts(roots).expect("a judge");
        let chain: Vec<_> = chain.iter().map(|one| der(one)).collect();
        let name = ServerName::try_from(name.to_owned()).expect("a name");
        let now = UnixTime::since_unix_epoch(Duration::from_secs(NOW));
        let judged = noting.verify_server_cert(&der(end), &chain, &name, &[], now);
        let noted = noting.seen.lock().expect("noted");
        assert_eq!(judged.is_ok(), noted.0 == Verdict::Good, "{judged:?}");
        noted
    }

    #[test]
    fn the_first_of_the_chain_to_end_is_named_whatever_the_verdict() {
        const NAME: &str = "gateway.example";
        let day = |year: i32| {
            let day = time::Date::from_calendar_date(year, time::Month::January, 1).unwrap();
            u64::try_from(day.midnight().assume_utc().unix_timestamp()).ok()
        };
        assert_eq!(noted(GOOD, &[], NAME, true), (Verdict::Good, day(2120)));
        assert_eq!(
            noted(THROUGH, &[MIDDLE], NAME, true),
            (Verdict::Good, day(2110)),
            "the one it leans on ends sooner"
        );
        assert_eq!(noted(OVER, &[], NAME, true), (Verdict::Over, day(2026)));
        assert_eq!(noted(GOOD, &[], NAME, false).0, Verdict::Refused);
        assert_eq!(noted(GOOD, &[], "other.example", true).0, Verdict::Name);
    }

    #[test]
    fn only_an_https_address_has_a_certificate() {
        let at = |host: &str, port| Some((host.to_owned(), port));
        assert_eq!(
            host_of(" https://gateway.example/ "),
            at("gateway.example", 443)
        );
        assert_eq!(host_of("https://[::1]:8443/deep?x=1"), at("::1", 8443));
        for none in ["", "gateway.example", "http://gateway.example", "wss://x"] {
            assert_eq!(host_of(none), None, "{none:?}");
        }
    }

    #[tokio::test]
    async fn an_address_that_speaks_no_tls_is_unreachable() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move {
            use tokio::io::AsyncWriteExt as _;
            // Answers with what is no handshake, and hangs up.
            while let Ok((mut stream, _)) = listener.accept().await {
                let _ = stream.write_all(b"HTTP/1.1 400 Bad Request\r\n\r\n").await;
            }
        });
        let found = look(&("127.0.0.1".into(), port), 7).await;
        assert_eq!(
            found,
            Certificate {
                verdict: Verdict::Unreachable,
                until: None,
                at: 7,
            }
        );
    }
}
