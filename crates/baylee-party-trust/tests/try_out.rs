//! The whole stack at once: TLS 1.3 with a bare host key, the code exchange
//! bound to that key, a machine in the middle, and a WebSocket on top.
//!
//! Every connection here is a real rustls session. Two ends are joined by
//! moving their bytes in memory, except for the WebSocket, which runs over
//! loopback.

#![forbid(unsafe_code)]

use baylee_party_trust::host::{CodeLock, HostKey};
use baylee_party_trust::knock::{Door, Knock, MAX_MESSAGE};
use baylee_party_trust::tls::{self, Line};
use baylee_party_trust::{HostId, JoinCode, TrustError};
use rustls::pki_types::{CertificateDer, PrivatePkcs8KeyDer};
use rustls::server::AlwaysResolvesServerRawPublicKeys;
use rustls::sign::CertifiedKey;
use rustls::{ClientConnection, Connection, ServerConnection};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use uuid::Uuid;

fn code(text: &str) -> JoinCode {
    JoinCode::typed(text).unwrap()
}

fn door() -> Door {
    Door {
        party: Uuid::now_v7(),
        round: 1,
    }
}

/// One guest-to-host session whose bytes the test carries.
struct Session {
    guest: Connection,
    host: Connection,
}

impl Session {
    fn open(key: &HostKey, config: Arc<rustls::ClientConfig>) -> Result<Self, rustls::Error> {
        let guest = ClientConnection::new(config, tls::server_name())?;
        Self::join(guest, ServerConnection::new(key.server_config())?)
    }

    fn join(guest: ClientConnection, host: ServerConnection) -> Result<Self, rustls::Error> {
        let mut session = Self {
            guest: guest.into(),
            host: host.into(),
        };
        for _ in 0..8 {
            carry(&mut session.guest, &mut session.host)?;
            carry(&mut session.host, &mut session.guest)?;
        }
        assert!(!session.guest.is_handshaking() && !session.host.is_handshaking());
        Ok(session)
    }

    /// The host the guest sees at the other end.
    fn presented(&self) -> HostId {
        let Connection::Client(guest) = &self.guest else {
            unreachable!("the guest is the client")
        };
        tls::presented(guest).unwrap()
    }

    fn carry_to_host(&mut self, message: &[u8]) -> Vec<u8> {
        say(&mut self.guest, &mut self.host, message)
    }

    fn carry_to_guest(&mut self, message: &[u8]) -> Vec<u8> {
        say(&mut self.host, &mut self.guest, message)
    }
}

fn carry(from: &mut Connection, to: &mut Connection) -> Result<(), rustls::Error> {
    let mut wire = Vec::new();
    while from.wants_write() {
        from.write_tls(&mut wire).unwrap();
    }
    let mut wire = wire.as_slice();
    while !wire.is_empty() {
        to.read_tls(&mut wire).unwrap();
        to.process_new_packets()?;
    }
    Ok(())
}

fn say(from: &mut Connection, to: &mut Connection, message: &[u8]) -> Vec<u8> {
    from.writer().write_all(message).unwrap();
    carry(from, to).unwrap();
    let mut heard = vec![0; message.len()];
    to.reader().read_exact(&mut heard).unwrap();
    heard
}

/// The guest joins over `session`, believing the host to be `believed`.
fn join(
    session: &mut Session,
    lock: &CodeLock,
    typed: &str,
    believed: HostId,
    door: Door,
) -> Result<(), TrustError> {
    let (knock, first) = Knock::start(&code(typed), believed, door)?;
    let (pending, answer) = lock.answer(&session.carry_to_host(&first))?;
    let proof = knock.finish(&session.carry_to_guest(&answer))?;
    assert!(
        [first.len(), answer.len(), proof.len()]
            .iter()
            .all(|&n| n <= MAX_MESSAGE)
    );
    pending.admit(&session.carry_to_host(&proof))
}

#[test]
fn the_right_code_opens_the_right_host() {
    let (key, door) = (HostKey::generate().unwrap(), door());
    let lock = CodeLock::new(&code("482913"), &key, door).unwrap();
    let mut session = Session::open(&key, tls::to_the_door()).unwrap();
    assert_eq!(Line::agreed(session.host.alpn_protocol()), Some(Line::Door));
    let presented = session.presented();
    assert_eq!(presented, key.id());
    assert_eq!(
        join(&mut session, &lock, "482 913", presented, door),
        Ok(())
    );

    // Every later connection demands this key.
    let again = Session::open(&key, tls::to_the_party(presented)).unwrap();
    assert_eq!(Line::agreed(again.host.alpn_protocol()), Some(Line::Party));
    assert_eq!(again.presented(), presented);
    let impostor = HostKey::generate().unwrap();
    assert!(Session::open(&impostor, tls::to_the_party(presented)).is_err());
}

#[test]
fn a_wrong_code_another_round_and_another_party_stay_outside() {
    let (key, door) = (HostKey::generate().unwrap(), door());
    let lock = CodeLock::new(&code("482913"), &key, door).unwrap();
    let mut session = Session::open(&key, tls::to_the_door()).unwrap();
    let host = session.presented();
    let refused = Err(TrustError::Refused);
    assert_eq!(join(&mut session, &lock, "482914", host, door), refused);
    let next = Door { round: 2, ..door };
    assert_eq!(join(&mut session, &lock, "482913", host, next), refused);
    let other = Door {
        party: Uuid::now_v7(),
        ..door
    };
    assert_eq!(join(&mut session, &lock, "482913", host, other), refused);
}

/// A machine between guest and host. It has its own key, since it cannot sign
/// a handshake with the host's, and passes every message on unchanged.
struct Relay {
    near: Session,
    far: Session,
}

impl Relay {
    fn between(key: &HostKey) -> Self {
        let own = HostKey::generate().unwrap();
        Self {
            near: Session::open(&own, tls::to_the_door()).unwrap(),
            far: Session::open(key, tls::to_the_door()).unwrap(),
        }
    }

    fn carry_to_host(&mut self, message: &[u8]) -> Vec<u8> {
        let passed = self.near.carry_to_host(message);
        self.far.carry_to_host(&passed)
    }

    fn carry_to_guest(&mut self, message: &[u8]) -> Vec<u8> {
        let passed = self.far.carry_to_guest(message);
        self.near.carry_to_guest(&passed)
    }
}

/// What the whole design stands on: the guest types the right code, the host
/// is there and answers, and still nobody gets in through the middle.
#[test]
fn a_relay_between_two_keys_fails_even_with_the_right_code() {
    let (key, door) = (HostKey::generate().unwrap(), door());
    let lock = CodeLock::new(&code("482913"), &key, door).unwrap();
    let mut relay = Relay::between(&key);
    let presented = relay.near.presented();
    assert_ne!(
        presented,
        key.id(),
        "the relay cannot present the host's key"
    );

    let (knock, first) = Knock::start(&code("482913"), presented, door).unwrap();
    let (_pending, answer) = lock.answer(&relay.carry_to_host(&first)).unwrap();
    // The guest gives no proof, so there is nothing the relay could pass on.
    assert_eq!(
        knock.finish(&relay.carry_to_guest(&answer)),
        Err(TrustError::Refused)
    );

    // The same relay with a guest that does not look at the presented key: it
    // gets through. Only the binding stopped it above, not a broken relay.
    let (knock, first) = Knock::start(&code("482913"), key.id(), door).unwrap();
    let (pending, answer) = lock.answer(&relay.carry_to_host(&first)).unwrap();
    let proof = knock.finish(&relay.carry_to_guest(&answer)).unwrap();
    assert_eq!(pending.admit(&relay.carry_to_host(&proof)), Ok(()));
}

/// A fake host learns one thing from a guest's attempt: whether its own guess
/// was the code. It never sees a proof for any other.
#[test]
fn a_fake_host_gets_one_guess_and_no_proof() {
    let (fake, door) = (HostKey::generate().unwrap(), door());
    let guess = CodeLock::new(&code("111111"), &fake, door).unwrap();
    let mut session = Session::open(&fake, tls::to_the_door()).unwrap();
    let (knock, first) = Knock::start(&code("482913"), session.presented(), door).unwrap();
    let (_pending, answer) = guess.answer(&session.carry_to_host(&first)).unwrap();
    assert_eq!(knock.finish(&answer), Err(TrustError::Refused));
}

#[test]
fn a_message_of_another_length_or_shape_is_not_part_of_the_exchange() {
    let (key, door) = (HostKey::generate().unwrap(), door());
    let lock = CodeLock::new(&code("482913"), &key, door).unwrap();
    let (_, first) = Knock::start(&code("482913"), key.id(), door).unwrap();
    let longer = [first.as_slice(), &[0]].concat();
    for broken in [
        &first[..first.len() - 1],
        &longer,
        &[],
        &[0xff; MAX_MESSAGE],
    ] {
        assert_eq!(lock.answer(broken).err(), Some(TrustError::Malformed));
    }
    let (knock, first) = Knock::start(&code("482913"), key.id(), door).unwrap();
    let (pending, mut answer) = lock.answer(&first).unwrap();
    *answer.last_mut().unwrap() ^= 1;
    assert_eq!(knock.finish(&answer), Err(TrustError::Refused));
    assert_eq!(pending.admit(&[0; 64]), Err(TrustError::Refused));

    // A proof belongs to its own attempt.
    let (knock, first) = Knock::start(&code("482913"), key.id(), door).unwrap();
    let (_, answer) = lock.answer(&first).unwrap();
    let proof = knock.finish(&answer).unwrap();
    let (other, _) = lock.answer(&first).unwrap();
    assert_eq!(other.admit(&proof), Err(TrustError::Refused));
}

/// The handshake itself turns away whatever is not a party's guest or host.
#[test]
fn only_our_protocol_with_a_bare_key_gets_a_connection() {
    let key = HostKey::generate().unwrap();
    let mut config = (*tls::to_the_door()).clone();
    config.alpn_protocols = vec![b"http/1.1".to_vec()];
    let stranger = ClientConnection::new(Arc::new(config), tls::server_name()).unwrap();
    let host = ServerConnection::new(key.server_config()).unwrap();
    assert!(Session::join(stranger, host).is_err());

    // A peer that names no line connects, and the host hangs up on it.
    let mut config = (*tls::to_the_door()).clone();
    config.alpn_protocols.clear();
    let silent = ClientConnection::new(Arc::new(config), tls::server_name()).unwrap();
    let host = ServerConnection::new(key.server_config()).unwrap();
    let session = Session::join(silent, host).unwrap();
    assert_eq!(Line::agreed(session.host.alpn_protocol()), None);

    // A browser or a tool that expects a certificate.
    #[expect(deprecated, reason = "the provider the project runs on")]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let web = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(rustls::RootCertStore::empty())
        .with_no_client_auth();
    let web = ClientConnection::new(Arc::new(web), tls::server_name()).unwrap();
    let host = ServerConnection::new(key.server_config()).unwrap();
    assert!(Session::join(web, host).is_err());
}

/// The client's table connection is a WebSocket with a bearer header. It runs
/// over the bare-key session unchanged.
#[test]
fn a_websocket_with_a_bearer_header_runs_inside() {
    use tungstenite::client::IntoClientRequest;
    use tungstenite::handshake::server::{ErrorResponse, Request, Response};

    let key = HostKey::generate().unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = key.server_config();
    let host = std::thread::spawn(move || {
        let (tcp, _) = listener.accept().unwrap();
        let tls = rustls::StreamOwned::new(ServerConnection::new(server).unwrap(), tcp);
        let mut bearer = None;
        let read = |request: &Request, response: Response| -> Result<Response, ErrorResponse> {
            bearer = request.headers().get("authorization").cloned();
            Ok(response)
        };
        let mut socket = tungstenite::accept_hdr(tls, read).unwrap();
        let heard = socket.read().unwrap();
        socket.send(heard).unwrap();
        bearer.unwrap().to_str().unwrap().to_owned()
    });

    let guest = ClientConnection::new(tls::to_the_party(key.id()), tls::server_name()).unwrap();
    let tls = rustls::StreamOwned::new(guest, TcpStream::connect(address).unwrap());
    let mut request = "wss://party.invalid/party".into_client_request().unwrap();
    request
        .headers_mut()
        .insert("authorization", "Bearer ticket".parse().unwrap());
    let (mut socket, _) = tungstenite::client(request, tls).unwrap();
    assert_eq!(tls::presented(&socket.get_ref().conn), Ok(key.id()));
    let frame = tungstenite::Message::binary(vec![7; 60_000]);
    socket.send(frame.clone()).unwrap();
    assert_eq!(socket.read().unwrap(), frame);
    assert_eq!(host.join().unwrap(), "Bearer ticket");
}

/// Whoever connected once has the host's public key and can show it. What they
/// cannot do is sign with it.
#[test]
fn a_host_that_shows_a_key_it_does_not_have_gets_no_connection() {
    // An Ed25519 key in PKCS#8, up to its 32 bytes.
    const PKCS8: [u8; 16] = [
        0x30, 0x2e, 2, 1, 0, 0x30, 5, 6, 3, 0x2b, 0x65, 0x70, 4, 0x22, 4, 0x20,
    ];
    let signing = |seed: u8| {
        let document = [PKCS8.to_vec(), vec![seed; 32]].concat();
        let key = PrivatePkcs8KeyDer::from(document);
        rustls::crypto::ring::sign::any_eddsa_type(&key).unwrap()
    };
    let key = signing(1);
    let shown = key.public_key().unwrap();
    let host = HostId::of_key(&shown).unwrap();
    for (seed, honest) in [(1, true), (2, false)] {
        let shown = CertificateDer::from(shown.as_ref().to_vec());
        let certified = Arc::new(CertifiedKey::new(vec![shown], signing(seed)));
        let mut config = (*HostKey::generate().unwrap().server_config()).clone();
        config.cert_resolver = Arc::new(AlwaysResolvesServerRawPublicKeys::new(certified));
        let config = Arc::new(config);
        for guest in [tls::to_the_door(), tls::to_the_party(host)] {
            let guest = ClientConnection::new(guest, tls::server_name()).unwrap();
            let host = ServerConnection::new(config.clone()).unwrap();
            assert_eq!(Session::join(guest, host).is_ok(), honest);
        }
    }
}
