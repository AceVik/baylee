//! Messages that came and do not open: each stands in its conversation as
//! one, says why, and is tried again when its sender's keys come
//! (`docs/client.md` §"Friends and chat").

#[allow(clippy::wildcard_imports)] // the machine's own vocabulary
use super::*;
use crate::social::disk::UNOPENED_FILE;

/// How many of them are kept to be tried again, and what they may weigh.
const UNOPENED_KEPT: usize = 128;
const UNOPENED_BYTES: usize = 1024 * 1024;
/// The same for the game's inbox in this device's file, the newest ones.
const STORED_KEPT: usize = 64;
const STORED_BYTES: usize = 256 * 1024;
/// How many of the account's inbox are remembered as shown.
const SHOWN_KEPT: usize = 512;
/// The first wait before the keys they lack are asked for again; it doubles
/// up to [`LONGEST_ASK_MS`].
const FIRST_ASK_MS: u64 = 10 * 1000;
const LONGEST_ASK_MS: u64 = 10 * 60 * 1000;

impl Dropping {
    /// What the line of a message dropped for this says; `None` for one that
    /// was not for this player to see, or stands there already.
    const fn phrase(self) -> Option<ChatPhrase> {
        match self {
            Self::UnknownDevice => Some(ChatPhrase::UnopenedKey),
            Self::Sealed | Self::Unreadable => Some(ChatPhrase::UnopenedDamaged),
            Self::Misaddressed => Some(ChatPhrase::MisaddressedDropped),
            Self::Body => Some(ChatPhrase::UnopenedNewer),
            Self::Ahead => Some(ChatPhrase::UnopenedAhead),
            Self::Conversation
            | Self::NotMember
            | Self::Blocked
            | Self::Seen
            | Self::TooOld
            | Self::Forgotten => None,
        }
    }

    /// Whether its sender's keys, once they come, may open it.
    const fn wants_keys(self) -> bool {
        matches!(self, Self::UnknownDevice | Self::Sealed)
    }

    /// Whether it may open later: with its sender's keys, under the right
    /// clock, or in a newer build.
    const fn may_open(self) -> bool {
        self.wants_keys() || matches!(self, Self::Ahead | Self::Body)
    }
}

/// A message that does not open, as it is kept.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Unopened {
    msg: Held,
    /// Its place in [`WHY`].
    why: u8,
    /// When it came, by this computer's clock.
    came: u64,
}

/// What the device's file of the unopened messages needs.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct UnopenedFile {
    /// It was read; until then nothing is written over it.
    ready: bool,
    /// It holds something.
    written: bool,
    /// It is not what is kept.
    pub(super) dirty: bool,
}

/// Why a message is kept unopened. The file holds the place in this list:
/// add at the end.
const WHY: [Dropping; 6] = [
    Dropping::Unreadable,
    Dropping::UnknownDevice,
    Dropping::Sealed,
    Dropping::Misaddressed,
    Dropping::Body,
    Dropping::Ahead,
];

impl Unopened {
    /// Why it does not open; one of a later build reads as damaged.
    fn why(&self) -> Dropping {
        WHY.get(usize::from(self.why))
            .copied()
            .unwrap_or(Dropping::Unreadable)
    }
}

impl Held {
    /// The id its line has while it is unopened. Its place in its inbox, and
    /// never the id its header claims: an unproven header must not take the
    /// place of a message that stands.
    pub(super) fn line_id(&self) -> String {
        let inbox = if self.retained { "account" } else { "game" };
        format!("unopened-{inbox}-{}", self.seq)
    }

    /// Whether both are the same delivery. Two gateways may number alike.
    pub(super) fn is(&self, other: &Self) -> bool {
        (self.retained, self.seq, &self.conv) == (other.retained, other.seq, &other.conv)
    }
}

impl Social {
    /// Shows `msg` as a message that cannot be opened. The account's inbox is
    /// read from its beginning at each start, so one shown before stands
    /// there again without counting as new.
    pub(super) fn show_unopened(&mut self, msg: &Held, conv: &ConvId, why: Dropping, now_ms: u64) {
        let Some(phrase) = why.phrase() else {
            return;
        };
        if self.contacts.is_blocked(&msg.from.tag) || !self.state.forgotten.keeps(conv, msg.at) {
            return;
        }
        let mut msg = msg.clone();
        // Its time is the service's word, and its sender was allowed there
        // when it came: the table may be over when it opens.
        msg.at = msg.at.min(self.service_time(now_ms) + AHEAD_MS);
        msg.legacy_member = true;
        let new = if msg.retained {
            self.first_shown(msg.line_id(), now_ms)
        } else {
            !self.unopened.iter().any(|kept| kept.msg.is(&msg))
        };
        self.put_unopened(&msg, conv, phrase, new, now_ms);
        self.keep_unopened(msg, why, now_ms);
    }

    /// Puts the line of `msg` into its conversation.
    fn put_unopened(
        &mut self,
        msg: &Held,
        conv: &ConvId,
        phrase: ChatPhrase,
        new: bool,
        now_ms: u64,
    ) {
        let id = msg.line_id();
        let hidden = self.state.ignored.contains(&msg.from.tag);
        let read = self.being_read(conv);
        let entry = self.conv_entry(conv, now_ms);
        entry.open |= new;
        entry.insert(ChatLine {
            key: LineKey {
                conv: conv.clone(),
                id: id.clone(),
            },
            at: msg.at,
            kind: LineKind::Unopened {
                from: Person {
                    tag: msg.from.tag.clone(),
                    handle: super::super::text::clean_name(&msg.from.handle),
                    guest: msg.from.guest,
                },
                phrase,
            },
            state: LineState::Final,
            hidden,
            mentions_me: false,
            failure: None,
            unchecked: false,
        });
        if new && !read && !hidden {
            entry.note_unread(&id);
        }
    }

    /// Whether the line `id` of the account's inbox is shown for the first
    /// time. Only so many are remembered, the latest shown.
    pub(super) fn first_shown(&mut self, id: String, now_ms: u64) -> bool {
        const LINES: &str = "unopened-";
        let seen = &mut self.state.seen;
        let new = seen.insert(id, now_ms).is_none();
        self.dirty |= new;
        let mut shown: Vec<(u64, String)> = seen
            .range(LINES.to_owned()..)
            .take_while(|(id, _)| id.starts_with(LINES))
            .map(|(id, at)| (*at, id.clone()))
            .collect();
        shown.sort_unstable();
        for (_, id) in shown.iter().rev().skip(SHOWN_KEPT) {
            seen.remove(id);
        }
        new
    }

    /// Keeps what may open later, and of the game's inbox, which hands each
    /// over once, whatever has a line.
    fn keep_unopened(&mut self, msg: Held, why: Dropping, now_ms: u64) {
        if msg.retained && !why.may_open() {
            return;
        }
        let place = WHY.iter().position(|kept| *kept == why).unwrap_or(0);
        let place = u8::try_from(place).unwrap_or(0);
        if why.wants_keys() {
            self.unopened_ask
                .entry((msg.from.tag.clone(), msg.retained))
                .or_insert((now_ms + FIRST_ASK_MS, 0));
        }
        self.unopened_file.dirty |= !msg.retained;
        if let Some(kept) = self.unopened.iter_mut().find(|kept| kept.msg.is(&msg)) {
            kept.why = place;
            return;
        }
        self.unopened.push(Unopened {
            msg,
            why: place,
            came: now_ms,
        });
        let mut bytes: usize = self.unopened.iter().map(|kept| kept.msg.bytes()).sum();
        while self.unopened.len() > UNOPENED_KEPT || bytes > UNOPENED_BYTES {
            bytes -= self.unopened.remove(0).msg.bytes();
        }
    }

    /// Writes down the game's messages that do not open: the gateway hands
    /// each over once, and is told so only after this.
    pub(super) fn flush_unopened(&mut self, out: &mut Vec<Effect>, rng: &mut dyn Entropy) {
        if !self.unopened_file.dirty || !self.unopened_file.ready {
            return;
        }
        self.unopened_file.dirty = false;
        let kept = self.unopened_kept();
        if kept.is_empty() && !self.unopened_file.written {
            return;
        }
        let Ok(json) = serde_json::to_vec(&kept).map(Zeroizing::new) else {
            return;
        };
        let key = self.device.vault_key();
        if let Ok(sealed) = at_rest_seal(key, RestKind::State, UNOPENED_FILE, &json, rng) {
            out.push(Effect::SaveUnopened(sealed));
            self.unopened_file.written = !kept.is_empty();
        }
    }

    /// What this device keeps of them: the newest of the game's inbox, and
    /// with the history off none.
    fn unopened_kept(&self) -> Vec<Unopened> {
        if self.prefs.history_days == 0 {
            return Vec::new();
        }
        let mut bytes = 0;
        let mut kept: Vec<Unopened> = self
            .unopened
            .iter()
            .rev()
            .filter(|kept| !kept.msg.retained)
            .take(STORED_KEPT)
            .take_while(|kept| {
                bytes += kept.msg.bytes();
                bytes <= STORED_BYTES
            })
            .cloned()
            .collect();
        kept.reverse();
        kept
    }

    /// Puts the lines the last run could not open back where they stood.
    /// Called with this device's own disk once the history is restored, like
    /// [`Self::restore_tables`].
    pub fn restore_unopened(&mut self, disk: &dyn ChatDisk, now_ms: u64) {
        let key = self.device.vault_key();
        let stored: Vec<Unopened> = disk
            .read(UNOPENED_FILE)
            .and_then(|bytes| at_rest_open(key, RestKind::State, UNOPENED_FILE, &bytes).ok())
            .and_then(|plain| serde_json::from_slice(&plain).ok())
            .unwrap_or_default();
        self.unopened_file.ready = true;
        self.unopened_file.written = !stored.is_empty();
        for mut kept in stored {
            // By this computer's clock, which may have been set back since.
            kept.came = kept.came.min(now_ms);
            let (Ok(conv), Some(phrase)) = (kept.msg.conv.parse::<Conv>(), kept.why().phrase())
            else {
                self.unopened_file.dirty = true;
                continue;
            };
            if kept.msg.retained
                || self.prefs.history_days == 0
                || now_ms - kept.came > MAX_AGE_MS
                || !self.state.forgotten.keeps(&conv, kept.msg.at)
                || self.unopened.iter().any(|known| known.msg.is(&kept.msg))
            {
                self.unopened_file.dirty = true;
                continue;
            }
            self.put_unopened(&kept.msg, &conv, phrase, false, now_ms);
            if kept.why().wants_keys() {
                self.unopened_ask
                    .insert((kept.msg.from.tag.clone(), false), (now_ms, 0));
            }
            self.unopened.push(kept);
        }
        self.clock_moved |= self.waits_for_the_clock();
        self.bump();
    }

    /// Takes the line of an unopened message away: it opened, or its sender
    /// is not heard any more.
    pub(super) fn drop_unopened(&mut self, msg: &Held) {
        let before = self.unopened.len();
        self.unopened.retain(|kept| !kept.msg.is(msg));
        self.unopened_file.dirty |= !msg.retained && self.unopened.len() != before;
        if let Ok(conv) = msg.conv.parse::<Conv>()
            && let Some(entry) = self.convs.iter_mut().find(|c| c.id == conv)
        {
            entry.remove_line(&msg.line_id());
        }
    }

    /// Forgets those of a chat the player deleted.
    pub(super) fn drop_forgotten_unopened(&mut self) {
        let forgotten = &self.state.forgotten;
        let before = self.unopened.len();
        self.unopened.retain(|kept| {
            let conv = kept.msg.conv.parse::<Conv>();
            conv.is_ok_and(|conv| forgotten.keeps(&conv, kept.msg.at))
        });
        self.unopened_file.dirty |= self.unopened.len() != before;
    }

    /// Whether a message waits for the right clock.
    pub(super) fn waits_for_the_clock(&self) -> bool {
        self.unopened
            .iter()
            .any(|kept| kept.why() == Dropping::Ahead)
    }

    /// Keys came, or the clock was measured: what may open now is tried again.
    pub(super) fn retry_unopened(
        &mut self,
        now_ms: u64,
        rng: &mut dyn Entropy,
        out: &mut Vec<Effect>,
    ) {
        let original = self.game_keys_active;
        // They were counted when they came, and one kept from an earlier run
        // may be of another gateway, whose numbers say nothing here.
        let high = self.high;
        for kept in self.unopened.clone() {
            if !kept.why().may_open() {
                continue;
            }
            let msg = kept.msg;
            self.select_key_scope(!msg.retained);
            let known = self.known_device(&msg.from.tag, &msg.from.device).is_some();
            if known && !self.is_fetching(&msg.from.tag) {
                self.receive(msg, true, now_ms, rng, out);
            }
        }
        self.high = high;
        self.select_key_scope(original);
    }

    /// Asks again for the keys messages lack: at once for one still held whose
    /// request nobody answered, and for the unopened later each time, for each
    /// sender apart, so that nobody's new messages keep the others' waiting.
    pub(super) fn ask_for_unopened(&mut self, now_ms: u64, out: &mut Vec<Effect>) {
        if self.link != Link::Welcomed {
            return;
        }
        let mut lacking: Vec<(String, bool)> = self
            .held
            .iter()
            .map(|held| (held.from.tag.clone(), held.retained))
            .collect();
        let unopened = &self.unopened;
        self.unopened_ask.retain(|(tag, retained), (at, asked)| {
            let waits = unopened.iter().any(|kept| {
                kept.why().wants_keys()
                    && kept.msg.retained == *retained
                    && kept.msg.from.tag == *tag
            });
            if waits && now_ms >= *at {
                *at = now_ms + (FIRST_ASK_MS << (*asked).min(8)).min(LONGEST_ASK_MS);
                *asked = asked.saturating_add(1);
                lacking.push((tag.clone(), *retained));
            }
            waits
        });
        let original = self.game_keys_active;
        for (tag, retained) in lacking {
            self.select_key_scope(!retained);
            self.request_keys(std::slice::from_ref(&tag), out);
        }
        self.select_key_scope(original);
    }

    /// The keys `device` of `tag` is known by here: a pinned one first, and
    /// one only the directory lists as well. The service that keeps the
    /// account says which devices it has; for somebody the player verified by
    /// hand, one they were not verified with is known and marked.
    pub(super) fn known_device(&self, tag: &str, device: &str) -> Option<(CachedDevice, bool)> {
        let contact = self.state.keys.get(tag)?;
        if let Some(pinned) = contact.pinned_device(device) {
            return Some((pinned.clone(), true));
        }
        let listed = contact.device(device)?;
        Some((listed.clone(), !contact.by_hand()))
    }
}
