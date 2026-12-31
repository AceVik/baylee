//! What an own line waits for and what it says meanwhile (`docs/client.md`
//! §"Friends and chat"): nothing waits in silence, and what is unsent
//! survives a restart.

#[allow(clippy::wildcard_imports)] // the machine's own vocabulary
use super::*;

/// The age at which a header is written anew before it is sealed. Both
/// services refuse one more than ten minutes from their own clock, and a
/// line may wait for days; its id stays, so a service that has it already
/// answers with the one it has.
const HEADER_FRESH_MS: u64 = 5 * 60 * 1000;
/// The longest wait between two tries of one line.
const LONGEST_WAIT_MS: u64 = 60 * 1000;
/// The most a game gateway's `Date` moves this computer's clock: more than
/// any wrong time zone, and no more than `seen` is kept longer for it.
pub(super) const LONGEST_OFFSET_MS: u64 = 24 * 60 * 60 * 1000;
/// How often somebody without chat is looked up again while a line waits.
const ASK_AGAIN_MS: u64 = 60 * 1000;
/// How long an own line not sent is kept over restarts.
const UNSENT_KEPT_MS: u64 = MAX_AGE_MS;
/// How many of them.
const UNSENT_KEPT: usize = 200;

/// A send not yet answered.
#[derive(Clone, Debug)]
pub(super) struct Pending {
    pub(super) req: u32,
    pub(super) key: LineKey,
    pub(super) hdr: Vec<u8>,
    /// When `hdr` was written, by the service's clock.
    hdr_at: u64,
    pub(super) body: Body,
    pub(super) reseals: u8,
    /// How often it was put off in a row.
    delays: u8,
    /// Its header was refused once and written anew.
    renewed: bool,
    /// An earlier try may have been taken without this client hearing of it:
    /// one of the last run, or one nobody answered. Until the account's inbox
    /// was read since (it holds a copy of everything taken), nothing else is
    /// sent under this id.
    unsure: bool,
    pub(super) wait: Wait,
    /// The wait the log was last told of.
    told: Option<Waiting>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Wait {
    /// For a member's keys, or to be sealed.
    Keys,
    /// For somebody to have a chat device at all.
    NoChat,
    /// For the player to agree to the new keys of somebody verified by hand.
    Verification,
    /// For the service's connection.
    Link,
    /// For `Sent` or `Refused`.
    Answer,
    /// Put off: again at this time.
    Retry(u64, Delay),
}

/// Why a send is put off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delay {
    /// The service takes no more for the moment.
    Busy,
    /// The service does not answer.
    Unreachable,
    /// The service's terms wait to be accepted.
    Terms,
}

impl Wait {
    /// The wait as a step names it.
    const fn named(self) -> Waiting {
        match self {
            Self::Keys => Waiting::Keys,
            Self::NoChat => Waiting::NoChat,
            Self::Verification => Waiting::Verification,
            Self::Link => Waiting::Link,
            Self::Answer => Waiting::Answer,
            Self::Retry(..) => Waiting::Retry,
        }
    }
}

/// An own line not sent, as the state file keeps it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Unsent {
    id: String,
    conv: String,
    at: u64,
    body: Body,
    /// It was refused and waits for the player rather than for a service.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    failed: bool,
}

/// Somebody verified by hand whose keys changed, while a line waits for the
/// player to agree ([`Social::key_ask`]).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct KeyAsk {
    /// Whom it is about.
    pub tag: String,
    /// Their name as shown.
    pub name: String,
    /// Exactly the keys an answer is for.
    pub expected: Vec<([u8; 32], [u8; 32])>,
}

impl Social {
    /// What stands beside an own line, or a received one that is marked:
    /// where it is on its way, or why it was not sent.
    #[must_use]
    pub fn line_status(&self, line: &ChatLine) -> (ChatPhrase, Vec<String>) {
        match line.state {
            LineState::Final if line.unchecked => (ChatPhrase::NotCompared, Vec::new()),
            LineState::Final => (ChatPhrase::MessageAccepted, Vec::new()),
            LineState::Failed => (line.failure.unwrap_or(ChatPhrase::SendFailed), Vec::new()),
            LineState::Pending => self.waits_for(&line.key),
        }
    }

    fn waits_for(&self, line: &LineKey) -> (ChatPhrase, Vec<String>) {
        let wait = self.outbox.iter().find(|p| p.key == *line).map(|p| p.wait);
        let phrase = match wait {
            Some(Wait::Link) => ChatPhrase::ChatOffline,
            Some(Wait::Keys) => ChatPhrase::ChatAwaitKeys,
            Some(Wait::NoChat) => {
                let who = self.chatless(&self.members(&line.conv).unwrap_or_default());
                let name = who.first().map(|tag| self.shown_name(&self.person_of(tag)));
                return (ChatPhrase::NoChatYet, vec![name.unwrap_or_default()]);
            }
            Some(Wait::Verification) => ChatPhrase::ChatVerifyKeys,
            Some(Wait::Retry(_, Delay::Busy)) => ChatPhrase::ChatRateRetry,
            Some(Wait::Retry(_, Delay::Unreachable)) => ChatPhrase::WaitsForServer,
            Some(Wait::Retry(_, Delay::Terms)) => ChatPhrase::WaitsForTerms,
            Some(Wait::Answer) | None => ChatPhrase::MessagePending,
        };
        (phrase, Vec::new())
    }

    /// Whom a line in `conv` waits to be agreed to, if any does: the
    /// conversation asks with its two answers right there
    /// ([`Intent::UseNewKeys`], or the safety sheet's [`Intent::Verify`]).
    #[must_use]
    pub fn key_ask(&self, conv: &ConvId) -> Option<KeyAsk> {
        let waits = |p: &Pending| p.key.conv == *conv && p.wait == Wait::Verification;
        if !self.outbox.iter().any(waits) {
            return None;
        }
        let keys = self.keys_for_scope(super::scope::game(conv));
        self.members(conv)?.into_iter().find_map(|tag| {
            let contact = keys.get(&tag).filter(|contact| {
                tag != self.me.tag && contact.requires_confirmation && !contact.devices.is_empty()
            })?;
            Some(KeyAsk {
                name: self.shown_name(&self.person_of(&tag)),
                expected: contact.public_keys(),
                tag,
            })
        })
    }

    /// What the player verified by hand among their contacts holds at a
    /// table's gateway too.
    pub(super) fn verified_everywhere(&mut self, tag: &str) {
        if self.account_transport
            && !self.game_keys_active
            && let Some(contact) = self.state.keys.get(tag)
            && let Some(game) = &mut self.state.game_keys
        {
            game.hold_to(tag, contact);
        }
    }

    /// The player blocked `tag`: what still waits to go to them does not.
    pub(super) fn fail_lines_to(&mut self, tag: &str, now_ms: u64) {
        let Some(conv) = Conv::dm(&self.me.tag, tag) else {
            return;
        };
        let (gone, kept): (Vec<_>, Vec<_>) = std::mem::take(&mut self.outbox)
            .into_iter()
            .partition(|p| p.key.conv == conv && p.wait != Wait::Answer);
        self.outbox = kept;
        for pending in gone {
            self.fail(&pending.key, ChatPhrase::SendNotAllowed, now_ms);
        }
    }

    /// Queues an own line that stands in its conversation.
    pub(super) fn enqueue(&mut self, key: LineKey, body: Body) {
        let req = self.next_req;
        self.next_req = self.next_req.wrapping_add(1).max(1);
        self.outbox.push(Pending {
            req,
            key,
            hdr: Vec::new(),
            hdr_at: 0,
            body,
            reseals: 0,
            delays: 0,
            renewed: false,
            unsure: false,
            wait: Wait::Keys,
            told: None,
        });
        self.dirty = true;
    }

    /// Whether the queue's `i`th has to wait for the account's inbox: it
    /// would go under a new header while an old one may have been taken. Such
    /// a line stands in the inbox and is done ([`Self::on_inbox_read`]).
    pub(super) fn must_look_first(&self, i: usize, now_ms: u64) -> bool {
        let pending = &self.outbox[i];
        self.account_transport
            && !super::scope::game(&pending.key.conv)
            && pending.unsure
            && !self.head_fresh(pending, now_ms)
    }

    fn head_fresh(&self, pending: &Pending, now_ms: u64) -> bool {
        !pending.hdr.is_empty()
            && self.service_time(now_ms).abs_diff(pending.hdr_at) <= HEADER_FRESH_MS
    }

    /// The account's inbox was read to its end: whatever was taken stands,
    /// and what still waits was not.
    pub fn on_inbox_read(&mut self, now_ms: u64, rng: &mut dyn Entropy) -> Vec<Effect> {
        let mut out = Vec::new();
        self.last_now = self.last_now.max(now_ms);
        for pending in &mut self.outbox {
            pending.unsure &= pending.wait == Wait::Answer;
        }
        self.finish(&mut out, rng);
        out
    }

    /// Gives the queue's `i`th a header the service takes: the one it has
    /// while that is fresh, so a try whose answer was lost is repeated byte
    /// for byte, and otherwise a new one under the same id.
    pub(super) fn head(&mut self, i: usize, now_ms: u64) {
        if self.head_fresh(&self.outbox[i], now_ms) {
            return;
        }
        let now = self.service_time(now_ms);
        let device = self.device.device_id();
        let pending = &mut self.outbox[i];
        pending.hdr = sealing::header_bytes(
            &pending.key.id,
            &pending.key.conv.to_string(),
            &self.me.tag,
            device,
            now,
        );
        pending.hdr_at = now;
    }

    /// How far this computer's clock is from the service's, in milliseconds
    /// (the service's minus ours); a few seconds count as none. Lines are
    /// dated by it, since both services refuse one from another time.
    pub fn set_clock_offset(&mut self, offset_ms: i64) {
        /// What a slow answer may look like.
        const NOTHING_MS: u64 = 30_000;
        let offset = if offset_ms.unsigned_abs() < NOTHING_MS {
            0
        } else {
            offset_ms
        };
        // It is another by a few milliseconds each time.
        let moved = offset.abs_diff(self.clock_offset) >= NOTHING_MS;
        self.clock_offset = offset;
        self.clock_moved |= moved && self.waits_for_the_clock();
    }

    /// The same from a game gateway, whose word moves the clock by a day at
    /// most: it decides what counts as too old and too new to be shown.
    pub fn set_gateway_clock(&mut self, offset_ms: i64) {
        let longest = LONGEST_OFFSET_MS.cast_signed();
        self.set_clock_offset(offset_ms.clamp(-longest, longest));
    }

    /// `now_ms` by the service's clock.
    pub(super) fn service_time(&self, now_ms: u64) -> u64 {
        now_ms.saturating_add_signed(self.clock_offset)
    }

    /// Notes what each send waits for, once per wait.
    pub(super) fn tell_waits(&mut self) {
        for i in 0..self.outbox.len() {
            let pending = &mut self.outbox[i];
            let wait = pending.wait.named();
            if pending.told != Some(wait) {
                pending.told = Some(wait);
                let (req, kind) = (pending.req, ConvKind::of(&pending.key.conv));
                if wait != Waiting::Answer {
                    self.step(Step::Waits { req, kind, wait });
                }
            }
        }
    }

    /// The service could not take send `req` now: it goes again by itself,
    /// later each time, and its line says why it waits.
    pub fn put_off(&mut self, req: u32, delay: Delay, now_ms: u64) {
        self.last_now = self.last_now.max(now_ms);
        if let Some(pending) = self.outbox.iter_mut().find(|p| p.req == req) {
            pending.put_off(delay, now_ms);
        }
        self.tell_waits();
        self.bump();
    }

    /// The service refused send `req` for its header, which on a computer
    /// with a wrong clock is one from another time: it is written anew by the
    /// service's clock once, and fails with that reason after.
    pub fn header_refused(&mut self, req: u32, now_ms: u64, rng: &mut dyn Entropy) -> Vec<Effect> {
        let mut out = Vec::new();
        self.last_now = self.last_now.max(now_ms);
        self.renew_header(req, now_ms);
        self.finish(&mut out, rng);
        out
    }

    pub(super) fn renew_header(&mut self, req: u32, now_ms: u64) {
        let Some(i) = self.outbox.iter().position(|p| p.req == req) else {
            return;
        };
        if self.outbox[i].renewed {
            let pending = self.outbox.remove(i);
            self.fail(&pending.key, ChatPhrase::SendStale, now_ms);
            return;
        }
        let pending = &mut self.outbox[i];
        pending.renewed = true;
        pending.hdr.clear();
        pending.wait = Wait::Keys;
    }

    /// The account's service refused send `req` for good.
    pub fn send_failed(
        &mut self,
        req: u32,
        phrase: ChatPhrase,
        now_ms: u64,
        rng: &mut dyn Entropy,
    ) -> Vec<Effect> {
        let mut out = Vec::new();
        self.last_now = self.last_now.max(now_ms);
        if let Some(i) = self.outbox.iter().position(|p| p.req == req) {
            let pending = self.outbox.remove(i);
            self.fail(&pending.key, phrase, now_ms);
        }
        self.finish(&mut out, rng);
        out
    }

    /// Lines whose time to try again has come, and people without chat to
    /// look up again; whether there is anything to do.
    pub(super) fn due(&mut self, now_ms: u64) -> bool {
        let mut due = false;
        for pending in &mut self.outbox {
            if matches!(pending.wait, Wait::Retry(at, _) if at <= now_ms) {
                pending.wait = Wait::Keys;
                due = true;
            }
        }
        let waits = self.outbox.iter().any(|p| p.wait == Wait::NoChat);
        if waits && now_ms >= self.ask_again_at {
            self.look_again(now_ms);
            due = true;
        }
        due
    }

    /// Whoever is known to have no chat may have it by now: their keys count
    /// as out of date, and what waits for them asks.
    pub(super) fn look_again(&mut self, now_ms: u64) {
        self.ask_again_at = now_ms + ASK_AGAIN_MS;
        self.stale
            .extend(self.state.keys.without_devices().map(str::to_owned));
        if let Some(game) = &self.state.game_keys {
            self.game_stale
                .extend(game.without_devices().map(str::to_owned));
        }
    }

    /// Every line that waits for `game`'s connection or its answer goes
    /// again: a service that has it already says so.
    pub(super) fn resend(&mut self, game: bool) {
        let both = !self.account_transport;
        for pending in &mut self.outbox {
            if (both || super::scope::game(&pending.key.conv) == game)
                && matches!(pending.wait, Wait::Link | Wait::Answer | Wait::Retry(..))
            {
                pending.delays = 0;
                pending.wait = Wait::Keys;
            }
        }
    }

    /// `game`'s connection went: what waited for its answer waits for it.
    pub(super) fn unlink(&mut self, game: bool) {
        let both = !self.account_transport;
        for pending in &mut self.outbox {
            if (both || super::scope::game(&pending.key.conv) == game)
                && pending.wait == Wait::Answer
            {
                pending.wait = Wait::Link;
                pending.unsure = true;
            }
        }
    }

    /// Whether what `conv` needs to be sent over is connected.
    pub(super) fn linked(&self, conv: &ConvId) -> bool {
        if self.account_transport && super::scope::game(conv) {
            self.game_linked
        } else {
            self.link == Link::Welcomed
        }
    }

    /// The game gateway's own connection, beside the account's service: up
    /// once it said who sits where. What waits for it goes then, and an
    /// account's devices there from before Baylee Central go, so that they
    /// stand in nobody's way (`docs/accounts/central-chat-sync.md`).
    pub fn on_game_link(&mut self, up: bool, now_ms: u64, rng: &mut dyn Entropy) -> Vec<Effect> {
        let mut out = Vec::new();
        self.last_now = self.last_now.max(now_ms);
        self.game_linked = up;
        if up {
            self.game_fetching.clear();
            self.resend(true);
            self.list_own_game_devices(&mut out);
        } else {
            self.unlink(true);
            // A delivery not acked is delivered again after reconnecting.
            self.held.retain(|held| held.retained);
            self.high = self.acked;
        }
        self.finish(&mut out, rng);
        out
    }

    /// The own lines not sent, as the state file keeps them: the ones to
    /// people and groups, and nothing with the history off.
    pub(super) fn unsent(&self) -> Vec<Unsent> {
        if self.prefs.history_days == 0 {
            return Vec::new();
        }
        let mut unsent: Vec<Unsent> = self
            .convs
            .iter()
            .filter(|conv| conv.id != Conv::Global)
            .flat_map(|conv| &conv.lines)
            .filter(|line| line.state != LineState::Final)
            // One that waited for the next start would come too late.
            .filter(|line| line.body().is_none_or(|body| body.invitation().is_none()))
            .filter_map(|line| {
                Some(Unsent {
                    id: line.key.id.clone(),
                    conv: line.key.conv.to_string(),
                    at: line.at,
                    body: line.body()?.clone(),
                    failed: line.state == LineState::Failed,
                })
            })
            .collect();
        unsent.sort_by_key(|line| line.at);
        unsent.split_off(unsent.len().saturating_sub(UNSENT_KEPT))
    }

    /// Puts the lines the last run did not send back where they stood: one
    /// to a person or a group goes on its way again, and one a service
    /// refused, or said at a table that may be over, asks the player.
    pub(super) fn restore_unsent(&mut self, now_ms: u64) {
        let unsent = std::mem::take(&mut self.state.unsent);
        self.take_up(unsent, now_ms);
    }

    /// Takes up the lines a merged copy of this chat had not sent, and lets
    /// go of those it knows to be sent. The copy an account starts from may
    /// be older than what lies on this computer: a line written while the
    /// account could not be reached waits here alone. Says whether any came.
    pub(super) fn merge_unsent(&mut self, unsent: Vec<Unsent>, now_ms: u64) -> bool {
        let convs = &self.convs;
        self.outbox.retain(|pending| {
            let line = convs
                .iter()
                .find(|conv| conv.id == pending.key.conv)
                .and_then(|conv| conv.line(&pending.key.id));
            line.is_none_or(|line| line.state != LineState::Final)
        });
        if self.prefs.history_days == 0 {
            return false;
        }
        self.take_up(unsent, now_ms)
    }

    /// Puts each of `unsent` where it stood, unless it stands here already,
    /// was sent or removed ([`super::StoredState::seen`]), or is too old.
    fn take_up(&mut self, unsent: Vec<Unsent>, now_ms: u64) -> bool {
        let room = UNSENT_KEPT.saturating_sub(self.unsent().len());
        let mut taken = 0;
        for unsent in unsent {
            let Ok(conv) = unsent.conv.parse::<Conv>() else {
                continue;
            };
            let here = self
                .conversation(&conv)
                .is_some_and(|held| held.line(&unsent.id).is_some());
            let foreign = matches!(conv, Conv::Dm { .. }) && conv.partner(&self.me.tag).is_none();
            if here
                || foreign
                || taken == room
                || self.state.seen.contains_key(&unsent.id)
                || !self.state.forgotten.keeps(&conv, unsent.at)
                || sealing::uuid_ms(&unsent.id).is_none()
                || now_ms.saturating_sub(unsent.at) > UNSENT_KEPT_MS
            {
                continue;
            }
            taken += 1;
            let failed = unsent.failed || super::scope::game(&conv);
            let key = LineKey {
                conv: conv.clone(),
                id: unsent.id,
            };
            self.put_own_line(&key, unsent.at, unsent.body.clone(), failed);
            if !failed {
                self.enqueue(key, unsent.body);
                if let Some(pending) = self.outbox.last_mut() {
                    pending.unsure = true;
                }
            }
        }
        taken > 0
    }

    /// Puts an own line not sent into its conversation.
    pub(super) fn put_own_line(&mut self, key: &LineKey, at: u64, body: Body, failed: bool) {
        let from = Person {
            tag: self.me.tag.clone(),
            handle: self.me.handle.clone(),
            guest: self.me.guest,
        };
        let entry = self.conv_entry(&key.conv, at);
        entry.open = true;
        entry.insert(ChatLine {
            key: key.clone(),
            at,
            kind: LineKind::Message {
                from,
                mine: true,
                body,
            },
            state: if failed {
                LineState::Failed
            } else {
                LineState::Pending
            },
            hidden: false,
            mentions_me: false,
            failure: failed.then_some(ChatPhrase::SendInterrupted),
            unchecked: false,
        });
    }
}

impl Pending {
    pub(super) fn put_off(&mut self, delay: Delay, now_ms: u64) {
        let wait = (RATE_RETRY_MS << self.delays.min(6)).min(LONGEST_WAIT_MS);
        self.delays = self.delays.saturating_add(1);
        self.unsure |= delay == Delay::Unreachable;
        self.wait = Wait::Retry(now_ms + wait, delay);
    }
}
