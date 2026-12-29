//! A stand-in for Central: it pairs a made-up account with a made-up master
//! key and keeps its document, and it writes down what it was asked.
use crate::{Account, Endpoint, ranked::Id};
use central_api::{
    SignedToken,
    presence::Choice,
    wire::{Identity, Request, Response},
};
use central_crypto::{
    Context,
    pairing::{PairingSecret, SealBinding},
    vault::{MasterKey, ObjectContext},
};
use std::{
    io::{Read as _, Write as _},
    net::{TcpListener, TcpStream},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};
use zeroize::Zeroizing;

/// The made-up pairing link: its handle and its secret.
pub(super) const LINK: ([u8; 32], [u8; 32]) = (HANDLE, SECRET);
const HANDLE: [u8; 32] = [7; 32];
const SECRET: [u8; 32] = [9; 32];
const ENDS_AT: i64 = 4_000_000_000;
/// The session, by which it is looked for where it must not be.
pub(super) const TOKEN: &str = "made-up-session-of-the-stand-in";
/// A `UUIDv7`, as every account has.
pub(super) const OWN: Id = [3, 3, 3, 3, 3, 3, 0x73, 3, 0x83, 3, 3, 3, 3, 3, 3, 3];
const IDENTITY: Identity = Identity {
    account: OWN,
    epoch: 1,
};

/// What the stand-in keeps, and whether its session still stands.
struct Kept {
    master: MasterKey,
    issuer: [u8; 32],
    client: Vec<u8>,
    document: Vec<u8>,
    revision: u64,
    presence: Choice,
    revoked: bool,
    down: bool,
    asked: Vec<serde_json::Value>,
    /// The next request finds Central busy; when one did, and how long it was
    /// until the one after.
    busy: bool,
    turned_away: Option<Instant>,
    waited: Option<Duration>,
}

pub(super) struct Central {
    endpoint: Endpoint,
    kept: Arc<Mutex<Kept>>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Central {
    pub(super) fn new() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let endpoint = Endpoint::development(&origin).unwrap();
        let mut kept = Kept {
            master: MasterKey::generate().unwrap(),
            issuer: endpoint.issuer(),
            client: Vec::new(),
            document: Vec::new(),
            revision: 1,
            presence: Choice::Online,
            revoked: false,
            down: false,
            asked: Vec::new(),
            busy: false,
            turned_away: None,
            waited: None,
        };
        kept.start_over();
        let kept = Arc::new(Mutex::new(kept));
        let stop = Arc::new(AtomicBool::new(false));
        let thread = std::thread::spawn({
            let (kept, stop) = (Arc::clone(&kept), Arc::clone(&stop));
            move || {
                while !stop.load(Ordering::Acquire) {
                    match listener.accept() {
                        Ok((stream, _)) => serve(stream, &kept),
                        Err(_) => std::thread::sleep(Duration::from_millis(1)),
                    }
                }
            }
        });
        Self {
            endpoint,
            kept,
            stop,
            thread: Some(thread),
        }
    }

    /// Signs the made-up account in, as a paired client is. Each sign-in finds
    /// the account as it was made.
    pub(super) fn account(&self) -> Account {
        self.start_over();
        let claim = Account::claim_pairing(self.endpoint.clone(), &HANDLE, &SECRET).unwrap();
        assert!(claim.approved().unwrap());
        let account = claim.redeem().unwrap().accept().unwrap();
        self.kept.lock().unwrap().asked.clear();
        account
    }

    pub(super) fn endpoint(&self) -> Endpoint {
        self.endpoint.clone()
    }

    /// Ends the session from outside, as a sign-in elsewhere does.
    pub(super) fn revoke(&self) {
        self.kept.lock().unwrap().revoked = true;
    }

    /// Answers no request until it is up again.
    pub(super) fn be_down(&self, down: bool) {
        self.kept.lock().unwrap().down = down;
    }

    /// Turns the next request away as a busy Central does.
    pub(super) fn be_busy_once(&self) {
        let mut kept = self.kept.lock().unwrap();
        (kept.busy, kept.waited) = (true, None);
    }

    /// How long the account waited before it asked the busy Central again.
    pub(super) fn waited(&self) -> Option<Duration> {
        self.kept.lock().unwrap().waited
    }

    /// Forgets what was asked until now, the sign-in's requests.
    pub(super) fn forget_what_was_asked(&self) {
        self.kept.lock().unwrap().asked.clear();
    }

    /// Every sign-in finds the account as it was made.
    pub(super) fn start_over(&self) {
        let mut kept = self.kept.lock().unwrap();
        kept.start_over();
        kept.asked.clear();
    }

    /// What was asked since the sign-in, without the ciphertext no two runs
    /// share.
    pub(super) fn asked(&self) -> Vec<serde_json::Value> {
        let mut asked = self.kept.lock().unwrap().asked.clone();
        for request in &mut asked {
            request.as_object_mut().unwrap().remove("document");
        }
        asked
    }
}

impl Drop for Central {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        let _ = self.thread.take().unwrap().join();
    }
}

impl Kept {
    fn start_over(&mut self) {
        let plain = br#"{"version":1,"gateways":[],"preferences":{},"legacy":null}"#;
        self.revision = 1;
        self.document = self.master.seal_object(self.object(1), plain).unwrap();
        self.presence = Choice::Online;
        self.revoked = false;
    }

    fn context(&self) -> Context {
        Context::new(self.issuer, OWN, 1).unwrap()
    }

    fn object(&self, revision: u64) -> ObjectContext {
        ObjectContext::new(self.context(), OWN, revision).unwrap()
    }

    fn answer(&mut self, request: Request) -> Option<Response> {
        Some(match request {
            Request::PairClaim { public_key, .. } => {
                self.client = public_key;
                Response::PairAccepted {
                    expires_at: ENDS_AT,
                }
            }
            Request::PairPoll { .. } => Response::Approved,
            Request::PairRedeem { .. } => {
                let binding = SealBinding {
                    context: self.context(),
                    handle: HANDLE,
                    expires_at: ENDS_AT,
                };
                let secret = PairingSecret::from_bytes(&SECRET).unwrap();
                let sealed = self
                    .master
                    .seal_for_pairing(&secret, &self.client, &binding)
                    .unwrap();
                Response::PairSession {
                    token: SignedToken::new(Zeroizing::new(TOKEN.into())).unwrap(),
                    identity: IDENTITY,
                    username: "ada".into(),
                    display_name: Some("Ada".into()),
                    tag: Some(0x1234),
                    sealed: sealed.to_vec(),
                    expires_at: ENDS_AT,
                }
            }
            _ if self.revoked => return None,
            Request::ReadDocument => Response::Document {
                revision: self.revision,
                document: self.document.clone(),
            },
            Request::WriteDocument { document, .. } => {
                self.revision += 1;
                self.document = document;
                Response::Done
            }
            Request::ConfirmRestore { .. } | Request::Logout | Request::AcceptTerms { .. } => {
                Response::Done
            }
            Request::TermsStatus => Response::TermsStatus {
                current: None,
                accepted: true,
            },
            Request::SessionStatus => Response::SessionStatus {
                identity: IDENTITY,
                expires_at: ENDS_AT,
                migration_closed: true,
            },
            Request::RenewSession => Response::Renewed {
                expires_at: ENDS_AT,
            },
            Request::SetPresence { choice } => {
                self.presence = choice;
                Response::Presence { choice }
            }
            Request::Presence => Response::Presence {
                choice: self.presence,
            },
            _ => return None,
        })
    }
}

fn serve(mut stream: TcpStream, kept: &Mutex<Kept>) {
    stream.set_nonblocking(false).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let mut head = Vec::new();
    let mut byte = [0];
    while !head.ends_with(b"\r\n\r\n") {
        if stream.read_exact(&mut byte).is_err() {
            return;
        }
        head.push(byte[0]);
    }
    let head = String::from_utf8(head).unwrap();
    // A page is another origin: the browser asks first whether it may.
    let origin = head
        .lines()
        .find_map(|line| {
            Some(
                line.split_once(": ")
                    .filter(|(name, _)| name.eq_ignore_ascii_case("origin"))?
                    .1,
            )
        })
        .map_or_else(String::new, |origin| {
            format!(
                "Access-Control-Allow-Origin: {origin}\r\nAccess-Control-Allow-Methods: POST\r\n\
                 Access-Control-Allow-Headers: authorization, content-type, {}, {}\r\n",
                central_api::PROTOCOL_HEADER,
                central_api::advent::framing::CAPABILITY_HEADER
            )
        });
    if head.starts_with("OPTIONS ") {
        return reply(stream, "204 No Content", &origin, &[]);
    }
    let length = head
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.eq_ignore_ascii_case("content-length")
                .then(|| value.trim().parse().unwrap())
        })
        .unwrap_or(0);
    let mut body = vec![0; length];
    stream.read_exact(&mut body).unwrap();
    let mut kept = kept.lock().unwrap();
    if kept.down {
        return reply(stream, "503 Service Unavailable", &origin, &[]);
    }
    if let Some(at) = kept.turned_away.take() {
        kept.waited = Some(at.elapsed());
    }
    if std::mem::take(&mut kept.busy) {
        kept.turned_away = Some(Instant::now());
        return reply(stream, "429 Too Many Requests", &origin, &[]);
    }
    kept.asked.push(serde_json::from_slice(&body).unwrap());
    let answer = serde_json::from_slice(&body)
        .ok()
        .and_then(|request| kept.answer(request));
    drop(kept);
    let (status, body) = answer.map_or(("401 Unauthorized", Vec::new()), |response| {
        ("200 OK", serde_json::to_vec(&response).unwrap())
    });
    reply(stream, status, &origin, &body);
}

fn reply(mut stream: TcpStream, status: &str, origin: &str, body: &[u8]) {
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\n{origin}Content-Length: {}\r\n\
         Connection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(&[head.as_bytes(), body].concat());
}
