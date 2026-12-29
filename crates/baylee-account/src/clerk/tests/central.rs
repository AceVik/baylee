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
    time::Duration,
};
use zeroize::Zeroizing;

const HANDLE: [u8; 32] = [7; 32];
const SECRET: [u8; 32] = [9; 32];
const ENDS_AT: i64 = 4_000_000_000;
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
    asked: Vec<serde_json::Value>,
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
            asked: Vec::new(),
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
        self.kept.lock().unwrap().start_over();
        let claim = Account::claim_pairing(self.endpoint.clone(), &HANDLE, &SECRET).unwrap();
        assert!(claim.approved().unwrap());
        let account = claim.redeem().unwrap().accept().unwrap();
        self.kept.lock().unwrap().asked.clear();
        account
    }

    /// Ends the session from outside, as a sign-in elsewhere does.
    pub(super) fn revoke(&self) {
        self.kept.lock().unwrap().revoked = true;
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
                    token: SignedToken::new(Zeroizing::new("made-up".into())).unwrap(),
                    identity: IDENTITY,
                    username: "ada".into(),
                    display_name: Some("Ada".into()),
                    tag: Some(1234),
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
    let length = String::from_utf8(head)
        .unwrap()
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
    kept.asked.push(serde_json::from_slice(&body).unwrap());
    let answer = serde_json::from_slice(&body)
        .ok()
        .and_then(|request| kept.answer(request));
    drop(kept);
    let (status, body) = answer.map_or(("401 Unauthorized", Vec::new()), |response| {
        ("200 OK", serde_json::to_vec(&response).unwrap())
    });
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(&[head.as_bytes(), &body].concat());
}
