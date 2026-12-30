//! A stand-in for Central and its website: it signs a made-up account in with a
//! made-up master key and keeps its document, and it writes down what it was
//! asked.
use crate::{Account, Endpoint, ranked::Id};
use central_api::{
    SignedToken, Token,
    presence::Choice,
    wire::{AccountSource, Identity, Request, Response},
};
use central_crypto::{
    Context,
    pairing::{PairingSecret, SealBinding, challenge_of},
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
    /// Which requests of a browser named the page they came from, and which page.
    referrers: Vec<(String, String)>,
    /// What the website approved for a page: the code, the challenge and the seal.
    approved: Vec<(Token, String, Vec<u8>)>,
    /// Central's half of what a page keeps of the master key.
    half: [u8; 32],
    /// Where the website sends the browser back to.
    page: String,
    revision: u64,
    presence: Choice,
    revoked: bool,
    /// Until when a renewal says that the session lives.
    renewed_until: i64,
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
        let endpoint = Endpoint::development(&origin)
            .and_then(|central| central.with_page(&origin, &origin))
            .unwrap();
        let mut kept = Kept {
            master: MasterKey::generate().unwrap(),
            issuer: endpoint.issuer(),
            client: Vec::new(),
            document: Vec::new(),
            referrers: Vec::new(),
            approved: Vec::new(),
            half: [7; 32],
            page: String::new(),
            revision: 1,
            presence: Choice::Online,
            revoked: false,
            renewed_until: ENDS_AT,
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

    /// The website, where the player says yes to the page that sent the browser
    /// to `address`: the fragment it comes back with.
    pub(super) fn consent(&self, address: &str) -> String {
        let site = format!("{}/authorize-page?request=", self.endpoint.site());
        let (_, asked) = address
            .strip_prefix(&site)
            .and_then(|address| address.split_once('#'))
            .expect("the website");
        self.kept.lock().unwrap().consent(asked)
    }

    pub(super) fn referrers(&self) -> Vec<(String, String)> {
        self.kept.lock().unwrap().referrers.clone()
    }

    /// The website is a page too, for a browser, and sends it back to `page`.
    pub(super) fn send_back_to(&self, page: String) {
        self.kept.lock().unwrap().page = page;
    }

    pub(super) fn endpoint(&self) -> Endpoint {
        self.endpoint.clone()
    }

    /// Ends the session from outside, as a sign-in elsewhere does.
    pub(super) fn revoke(&self) {
        self.kept.lock().unwrap().revoked = true;
    }

    /// Renews sessions only until `until`, in Unix seconds.
    pub(super) fn renew_until(&self, until: i64) {
        self.kept.lock().unwrap().renewed_until = until;
    }

    /// Gives another half than the one the page's record was sealed under.
    pub(super) fn lose_the_half(&self) {
        self.kept.lock().unwrap().half = [8; 32];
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

    /// The website's half: it seals the master key to the page's key.
    fn consent(&mut self, asked: &str) -> String {
        let field = |name: &str| {
            asked
                .split('&')
                .find_map(|field| field.strip_prefix(name)?.strip_prefix('='))
                .unwrap()
        };
        let key = Token::from_hex(field("key")).unwrap().to_secret_bytes();
        let (code, secret) = (Token::generate().unwrap(), Token::generate().unwrap());
        let binding = SealBinding {
            context: self.context(),
            handle: *code.to_secret_bytes(),
            expires_at: ENDS_AT,
        };
        let sealed = PairingSecret::from_bytes(secret.to_secret_bytes().as_ref())
            .and_then(|secret| {
                self.master
                    .seal_for_pairing(&secret, key.as_ref(), &binding)
            })
            .unwrap();
        let fragment = format!(
            "#code={}&secret={}&state={}",
            code.hex().as_str(),
            secret.hex().as_str(),
            field("state")
        );
        self.approved
            .push((code, field("challenge").to_owned(), sealed.to_vec()));
        fragment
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
            // The code is spent, whether the verifier fits or not.
            Request::PageRedeem { code, verifier } => {
                let named = |held: &(Token, _, _)| held.0.digest() == code.digest();
                let at = self.approved.iter().position(named)?;
                let (_, challenge, sealed) = self.approved.remove(at);
                let shown = Zeroizing::new(challenge_of(&verifier.try_into().ok()?));
                if Token::from_secret_bytes(shown).hex().as_str() != challenge {
                    return None;
                }
                Response::PageSession {
                    token: SignedToken::new(Zeroizing::new(TOKEN.into())).unwrap(),
                    identity: IDENTITY,
                    username: "ada".into(),
                    display_name: Some("Ada".into()),
                    tag: Some(0x1234),
                    sealed,
                    seal_until: ENDS_AT,
                    expires_at: ENDS_AT,
                    ends_at: ENDS_AT,
                    half: self.half.to_vec(),
                }
            }
            _ if self.revoked => return None,
            Request::PageHalf {} => Response::PageHalf {
                half: self.half.to_vec(),
            },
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
                expires_at: self.renewed_until,
            },
            Request::AccountSummary => Response::AccountSummary {
                identity: IDENTITY,
                username: "ada".into(),
                display_name: Some("Ada".into()),
                tag: Some(0x1234),
                source: AccountSource::Registered,
                recovery: false,
                admin: false,
                signed_in_at: 0,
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
    if let Some(from) = head.lines().find_map(|line| {
        let (name, value) = line.split_once(": ")?;
        name.eq_ignore_ascii_case("referer").then_some(value)
    }) {
        let asked = head.split_whitespace().nth(1).unwrap_or_default();
        let path = asked.split('?').next().unwrap_or_default();
        let named = (path.to_owned(), from.to_owned());
        // What the website's own page asks for next is not the player's page.
        if path != "/consent" {
            kept.lock().unwrap().referrers.push(named);
        }
    }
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
    if head.starts_with("GET /authorize-page?request=") {
        return reply(stream, "200 OK", "", WEBSITE.as_bytes());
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
    if head.starts_with("POST /consent ") {
        let answer = kept.consent(std::str::from_utf8(&body).unwrap());
        let back = format!("{}{answer}", kept.page);
        return reply(stream, "200 OK", &origin, back.as_bytes());
    }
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
    let Ok(request) = serde_json::from_slice(&body) else {
        drop(kept);
        panic!("Central knows no such request: {head}");
    };
    kept.asked.push(request);
    let answer = serde_json::from_slice(&body)
        .ok()
        .and_then(|request| kept.answer(request));
    drop(kept);
    let (status, body) = answer.map_or(("401 Unauthorized", Vec::new()), |response| {
        ("200 OK", serde_json::to_vec(&response).unwrap())
    });
    reply(stream, status, &origin, &body);
}

/// The website's page for a player who says yes at once. It has its icon in
/// itself, or the browser would come and ask for one.
const WEBSITE: &str = "<!doctype html><link rel=icon href=data:,><script>\
    fetch('/consent', {method: 'POST', body: location.hash.slice(1)})\
    .then(answer => answer.text()).then(back => location.replace(back))</script>";

fn reply(mut stream: TcpStream, status: &str, origin: &str, body: &[u8]) {
    let kind = if body == WEBSITE.as_bytes() {
        "text/html"
    } else {
        "application/json"
    };
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\n{origin}Content-Length: {}\r\n\
         Connection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(&[head.as_bytes(), body].concat());
}
