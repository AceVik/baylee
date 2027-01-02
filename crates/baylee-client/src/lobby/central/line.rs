//! What the account's program tells the lobby beside the answers to its jobs:
//! whether the session lives, and what Central's push socket says.
use baylee_client_core::social::presence;
use bevy::platform::time::Instant;
use std::{
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::Duration,
};

/// Written by the account's program, read by the lobby in every frame.
pub(super) struct Line {
    pub(super) unproven: AtomicBool,
    pub(super) refresh: AtomicBool,
    pub(super) proof: Mutex<Option<std::sync::mpsc::SyncSender<zeroize::Zeroizing<String>>>>,
    /// The session lives.
    pub(super) active: AtomicBool,
    /// It ran out because nobody used the page.
    pub(super) unused: AtomicBool,
    /// The program leaves the Central session open when it stops.
    pub(super) stays: AtomicBool,
    /// Whether the push socket is connected.
    pub(super) ws_live: AtomicBool,
    /// Grows with every `chat` or `social` event.
    pub(super) chat_seq: AtomicU64,
    /// Grows with every `social` event.
    pub(super) social_seq: AtomicU64,
    /// Grows with every `presence` event.
    pub(super) presence_seq: AtomicU64,
    /// Grows whenever the push socket says `ready`: Central forgets what a
    /// client reported with its socket, so the report goes again.
    pub(super) ready_seq: AtomicU64,
    /// What the push socket last said of presence.
    pub(super) seen: Mutex<Seen>,
    /// Who waits for a call's letters ([`super::Handle::on_call`]).
    pub(super) caller: Mutex<Option<Ring>>,
}

/// Told on the account's thread that a call may have something to say.
pub(super) type Ring = Box<dyn Fn() + Send>;

impl Default for Line {
    fn default() -> Self {
        Self {
            unproven: AtomicBool::default(),
            refresh: AtomicBool::default(),
            proof: Mutex::default(),
            active: AtomicBool::new(true),
            unused: AtomicBool::default(),
            stays: AtomicBool::default(),
            ws_live: AtomicBool::default(),
            chat_seq: AtomicU64::default(),
            social_seq: AtomicU64::default(),
            presence_seq: AtomicU64::default(),
            ready_seq: AtomicU64::default(),
            seen: Mutex::default(),
            caller: Mutex::default(),
        }
    }
}

impl Line {
    /// The session has ended: signed out, or revoked at Central.
    pub(super) fn end(&self) {
        self.unproven.store(false, Ordering::Release);
        self.refresh.store(false, Ordering::Release);
        if let Ok(mut question) = self.proof.lock() {
            question.take();
        }
        self.ws_live.store(false, Ordering::Release);
        self.active.store(false, Ordering::Release);
    }
}

/// The push socket, dialled again whenever it goes.
pub(super) struct Push {
    socket: Option<Socket>,
    /// What the socket is told first, once it is open.
    greeting: Option<zeroize::Zeroizing<Vec<u8>>>,
    redial: Redial,
    next_dial: Instant,
}

pub(super) type Socket = (crate::transport::WsSender, crate::transport::WsReceiver);

/// What the push socket may bring at once.
pub(super) fn options() -> ewebsock::Options {
    ewebsock::Options {
        max_incoming_frame_size: 4096,
        ..ewebsock::Options::default()
    }
}

impl Default for Push {
    fn default() -> Self {
        Self {
            socket: None,
            greeting: None,
            redial: Redial::default(),
            next_dial: Instant::now(),
        }
    }
}

impl Push {
    /// Whether it is time to dial.
    pub(super) fn due(&self) -> bool {
        self.socket.is_none() && Instant::now() >= self.next_dial
    }

    /// What dialling came to. A page's socket shows its `ticket` before anything
    /// else; an installed client's says who it is as it dials.
    pub(super) fn dialled(&mut self, socket: Option<Socket>, ticket: Option<&str>) {
        self.greeting = ticket.map(|ticket| zeroize::Zeroizing::new(ticket.into()));
        if socket.is_none() {
            self.next_dial = self.redial.next_dial(Instant::now());
        }
        self.socket = socket;
    }

    /// Hears what the socket said since the last call. A `revoked` ends the
    /// session.
    pub(super) fn hear(&mut self, line: &Line) {
        let Some((sender, receiver)) = &mut self.socket else {
            return;
        };
        for event in crate::transport::drain_socket(receiver) {
            match event {
                ewebsock::WsEvent::Message(ewebsock::WsMessage::Text(text)) => {
                    let Ok(frame) = serde_json::from_str(&text) else {
                        continue;
                    };
                    if !line.frame(frame) {
                        return line.end();
                    }
                }
                ewebsock::WsEvent::Opened => {
                    if let Some(mut greeting) = self.greeting.take() {
                        sender.send(ewebsock::WsMessage::Binary(std::mem::take(&mut greeting)));
                    }
                }
                ewebsock::WsEvent::Message(_) => {}
                ewebsock::WsEvent::Closed | ewebsock::WsEvent::Error(_) => {
                    line.ws_live.store(false, Ordering::Release);
                    line.forget_seen();
                    return self.dialled(None, None);
                }
            }
        }
        if line.ws_live.load(Ordering::Acquire) {
            self.redial.live(Instant::now());
        }
    }
}

impl Line {
    /// A push socket that went no longer speaks for Central: what it said of
    /// presence is forgotten, and until the next one has spoken a game
    /// gateway's word of a friend stands again (`docs/client/contacts.md`
    /// §"The contact status").
    fn forget_seen(&self) {
        if let Ok(mut seen) = self.seen.lock()
            && *seen != Seen::default()
        {
            *seen = Seen::default();
            self.presence_seq.fetch_add(1, Ordering::AcqRel);
        }
    }

    fn ring(&self) {
        if let Ok(caller) = self.caller.lock()
            && let Some(ring) = caller.as_ref()
        {
            ring();
        }
    }

    /// Takes one frame; `false` when Central revoked the session.
    fn frame(&self, frame: CentralWsPush) -> bool {
        let event = frame.event.clone();
        if matches!(event.as_str(), "ready" | "presence" | "table")
            && let Ok(mut held) = self.seen.lock()
        {
            take_frame(&mut held, frame);
        }
        let grow = |seqs: &[&AtomicU64]| {
            for seq in seqs {
                seq.fetch_add(1, Ordering::AcqRel);
            }
        };
        match event.as_str() {
            "ready" => {
                self.ws_live.store(true, Ordering::Release);
                grow(&[&self.chat_seq, &self.social_seq, &self.ready_seq]);
                // What came while no socket stood was told to nobody.
                self.ring();
            }
            "call" => self.ring(),
            "chat" => grow(&[&self.chat_seq]),
            "social" => grow(&[&self.social_seq, &self.chat_seq]),
            "presence" | "table" => grow(&[&self.presence_seq]),
            "revoked" => return false,
            _ => {}
        }
        true
    }
}

/// How soon Central's `/v1/ws` push socket is dialled again after a dial
/// that failed or a socket that closed; each failure in a row doubles it.
const REDIAL_FIRST: Duration = Duration::from_secs(2);
/// The longest wait between two dials of the push socket: a Central that is
/// down costs one thread and handshake a minute, not one every 2 s.
const REDIAL_MAX: Duration = Duration::from_mins(1);
/// How long a push socket must have stood live for its close to start the
/// redials over at [`REDIAL_FIRST`]. Saying "ready" is not enough: a Central
/// that accepts and closes again at once is backed off like one that refuses.
const REDIAL_SETTLED: Duration = Duration::from_secs(30);

/// The pace of the push socket's redials.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Redial {
    /// The wait the next failure gets.
    wait: Duration,
    /// Since when the socket standing now has said it is live.
    live_since: Option<Instant>,
}

impl Default for Redial {
    fn default() -> Self {
        Self {
            wait: REDIAL_FIRST,
            live_since: None,
        }
    }
}

impl Redial {
    /// The socket standing says it is live (its first saying counts).
    pub(super) fn live(&mut self, now: Instant) {
        self.live_since.get_or_insert(now);
    }

    /// When to dial next, after a dial that failed or a socket that closed
    /// at `now`: the wait doubles each time, unless the socket that closed
    /// stood live for [`REDIAL_SETTLED`].
    pub(super) fn next_dial(&mut self, now: Instant) -> Instant {
        let stood = self
            .live_since
            .take()
            .map_or(Duration::ZERO, |at| now.saturating_duration_since(at));
        if stood >= REDIAL_SETTLED {
            self.wait = REDIAL_FIRST;
        }
        let wait = self.wait;
        self.wait = (self.wait * 2).min(REDIAL_MAX);
        now + wait
    }
}

/// What Central's push socket last said of presence
/// (`docs/client/contacts.md` §"The contact status").
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Seen {
    /// The caller's accepted Central friends that are shown, by public tag,
    /// each with what Central says of it; a friend who chose offline is not
    /// among them.
    pub(crate) friends: std::collections::BTreeMap<String, presence::Shown>,
    /// The account's own choice, as Central keeps it. `None` before the
    /// socket's first `presence` frame, and from a Central that keeps none.
    pub(crate) me: Option<presence::Choice>,
    /// Whether the socket has said `presence` since it opened.
    pub(crate) told: bool,
    /// The tables friends share, by tag, as `table` frames said them and
    /// within Central's bounds (`presence::Table::valid`): kept until a frame
    /// clears one, a `presence` frame no longer lists the friend, or the
    /// socket goes. Used only while the friend is shown playing or at a table.
    pub(crate) tables: std::collections::BTreeMap<String, presence::Table>,
    /// Whether this socket's `ready` said Central takes a table with a
    /// report (`"tables":true`): an older Central refuses a report that
    /// carries one, so none is sent to it.
    pub(crate) takes_tables: bool,
}

/// The most friends' tables kept at once: as many friends as Central lets an
/// account have (`central_api::social::MAX_CONTACTS`), so a Central that names
/// tags it never lists cannot grow the map.
const MAX_TABLES: usize = 300;

#[derive(serde::Deserialize)]
struct CentralWsPush {
    event: String,
    #[serde(default)]
    online: Vec<String>,
    /// One letter per tag of `online`; absent from a Central before the status.
    #[serde(default)]
    states: Option<String>,
    /// The account's own choice; absent from a Central before the status.
    #[serde(default)]
    me: Option<String>,
    /// `ready`'s announcement that Central takes a table with a report; any
    /// value is read, and only `true` counts, so a later shape of it never
    /// costs the `ready` frame.
    #[serde(default)]
    tables: Option<serde_json::Value>,
    /// The friend a `table` frame is about.
    #[serde(default)]
    tag: Option<String>,
    /// The table it shares, read leniently: one that does not decode, or is
    /// absent, clears the friend's.
    #[serde(default, deserialize_with = "presence::Table::lenient")]
    table: Option<presence::Table>,
}

/// What a `ready`, `presence` or `table` frame changes of what the socket
/// said (`docs/client/contacts.md` §"The contact status"); any other event
/// changes nothing of it. `ready` says whether Central takes a table with a
/// report; a `presence` frame replaces the friends shown and the choice, and
/// forgets the tables of friends it no longer lists; a `table` frame sets or
/// clears one friend's table, keeping one only within Central's bounds. A tag
/// not yet held is taken only while fewer than [`MAX_TABLES`] are: the frame
/// comes before the `presence` frame that lists the friend, so it cannot wait
/// for that list.
fn take_frame(held: &mut Seen, parsed: CentralWsPush) {
    match parsed.event.as_str() {
        "ready" => {
            held.takes_tables =
                parsed.tables.as_ref().and_then(serde_json::Value::as_bool) == Some(true);
        }
        "presence" => {
            // A frame that says less (an older Central, a letter not known)
            // shows its friends online.
            let friends: std::collections::BTreeMap<String, presence::Shown> =
                presence::Shown::read(&parsed.online, parsed.states.as_deref())
                    .into_iter()
                    .map(|(tag, shown)| (tag.to_owned(), shown))
                    .collect();
            held.tables.retain(|tag, _| friends.contains_key(tag));
            held.friends = friends;
            held.me = parsed.me.as_deref().and_then(presence::Choice::named);
            held.told = true;
        }
        "table" => {
            let Some(tag) = parsed
                .tag
                .filter(|tag| baylee_protocol::social::valid_tag(tag))
            else {
                return;
            };
            match parsed.table.filter(presence::Table::valid) {
                Some(table) if held.tables.len() < MAX_TABLES || held.tables.contains_key(&tag) => {
                    held.tables.insert(tag, table);
                }
                Some(_) => {}
                None => {
                    held.tables.remove(&tag);
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_push_socket_backs_off_while_it_fails_and_starts_over_once_it_stood() {
        let t = Instant::now();
        let mut redial = Redial::default();
        let waits: Vec<Duration> = (0..8).map(|_| redial.next_dial(t) - t).collect();
        assert_eq!(waits[0], REDIAL_FIRST);
        assert_eq!(waits[1], REDIAL_FIRST * 2);
        assert!(waits.windows(2).all(|w| w[0] <= w[1]));
        assert_eq!(waits[7], REDIAL_MAX, "capped, never every 2 s for ever");
        // Live, said ready, closed a second later: still backed off.
        redial.live(t);
        let closed = t + Duration::from_secs(1);
        assert_eq!(redial.next_dial(closed) - closed, REDIAL_MAX);
        // A socket that stood starts the redials over; only its first
        // saying it is live counts.
        redial.live(t);
        redial.live(t + REDIAL_SETTLED);
        let closed = t + REDIAL_SETTLED;
        assert_eq!(redial.next_dial(closed) - closed, REDIAL_FIRST);
        assert_eq!(redial.next_dial(closed) - closed, REDIAL_FIRST * 2);
    }

    /// One frame as the socket reader reads it.
    fn frame(text: &str) -> CentralWsPush {
        serde_json::from_str(text).expect("a frame the reader takes")
    }

    const TABLE: &str = r#"{"origin":"https://gateway.example","game":"01937d4e-7b1c-7000-8000-000000000001","name":"Friday \"draft\"","seats":4,"taken":2}"#;

    fn table_frame(tag: &str, table: &str) -> CentralWsPush {
        frame(&format!(
            r#"{{"event":"table","tag":"{tag}","table":{table}}}"#
        ))
    }

    #[test]
    fn only_a_ready_that_says_tables_lets_a_table_be_sent() {
        let mut seen = Seen::default();
        // an older Central's ready, and every other shape of the field
        for ready in [
            r#"{"event":"ready"}"#,
            r#"{"event":"ready","tables":false}"#,
            r#"{"event":"ready","tables":"true"}"#,
            r#"{"event":"ready","tables":1}"#,
            r#"{"event":"ready","tables":{"v":2}}"#,
        ] {
            take_frame(&mut seen, frame(ready));
            assert!(!seen.takes_tables, "{ready}");
        }
        take_frame(&mut seen, frame(r#"{"event":"ready","tables":true}"#));
        assert!(seen.takes_tables);
        // and the next socket's ready says it anew
        take_frame(&mut seen, frame(r#"{"event":"ready"}"#));
        assert!(!seen.takes_tables);
    }

    #[test]
    fn a_friend_s_table_is_kept_from_before_its_presence_until_it_is_cleared_or_unlisted() {
        let mut seen = Seen::default();
        // the table comes first, then the frame that lists the friend
        take_frame(&mut seen, table_frame("002a", TABLE));
        take_frame(
            &mut seen,
            frame(r#"{"event":"presence","online":["002a","1000"],"states":"to","me":"online"}"#),
        );
        let held = seen.tables.get("002a").expect("kept");
        assert_eq!((held.name.as_str(), held.taken), ("Friday \"draft\"", 2));
        assert_eq!(
            seen.friends.get("002a").and_then(|shown| shown.activity),
            Some(presence::Activity::Table)
        );
        // a seat taken: the table alone changes
        take_frame(
            &mut seen,
            table_frame("002a", &TABLE.replace("\"taken\":2", "\"taken\":3")),
        );
        assert_eq!(seen.tables.get("002a").map(|table| table.taken), Some(3));
        // a clearing frame, a table out of bounds, one that does not decode
        for clearing in [
            frame(r#"{"event":"table","tag":"002a"}"#),
            table_frame("002a", &TABLE.replace("https://", "http://")),
            table_frame("002a", &TABLE.replace("Friday", "Fri\\nday")),
            table_frame("002a", &TABLE.replace("\"seats\":4", "\"seats\":400")),
            table_frame("002a", "null"),
        ] {
            take_frame(&mut seen, table_frame("002a", TABLE));
            take_frame(&mut seen, clearing);
            assert!(seen.tables.is_empty());
        }
        // a frame whose tag is no tag changes nothing
        take_frame(&mut seen, table_frame("002a", TABLE));
        for tag in ["", "2a", "002A", "0000002a", "../x"] {
            take_frame(
                &mut seen,
                frame(&format!(r#"{{"event":"table","tag":"{tag}"}}"#)),
            );
            take_frame(&mut seen, table_frame(tag, TABLE));
        }
        assert_eq!(seen.tables.keys().collect::<Vec<_>>(), ["002a"]);
        // a presence that no longer lists the friend forgets its table
        take_frame(
            &mut seen,
            frame(r#"{"event":"presence","online":["1000"],"states":"o","me":"online"}"#),
        );
        assert!(seen.tables.is_empty());
        // and a frame of no kind it knows changes nothing
        take_frame(&mut seen, table_frame("1000", TABLE));
        let before = seen.clone();
        take_frame(&mut seen, frame(r#"{"event":"pictures","tag":"1000"}"#));
        assert_eq!(seen, before);
    }

    #[test]
    fn tags_central_never_lists_cannot_grow_the_tables_past_a_friend_list() {
        let mut seen = Seen::default();
        for index in 0..=MAX_TABLES {
            take_frame(
                &mut seen,
                table_frame(&format!("{:x}", 0x1000 + index), TABLE),
            );
        }
        assert_eq!(seen.tables.len(), MAX_TABLES);
        // one held already is still changed, and one cleared makes room
        take_frame(
            &mut seen,
            table_frame("1000", &TABLE.replace("\"taken\":2", "\"taken\":4")),
        );
        assert_eq!(seen.tables.get("1000").map(|table| table.taken), Some(4));
        take_frame(&mut seen, frame(r#"{"event":"table","tag":"1000"}"#));
        take_frame(&mut seen, table_frame("ffff", TABLE));
        assert!(seen.tables.contains_key("ffff"));
    }
}
