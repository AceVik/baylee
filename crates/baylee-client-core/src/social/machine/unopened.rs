//! Messages that came and do not open: each stands in its conversation as
//! one, says why, and is tried again when its sender's keys come
//! (`docs/client.md` §"Friends and chat").

#[allow(clippy::wildcard_imports)] // the machine's own vocabulary
use super::*;

/// How many of them are kept to be tried again, and what they may weigh.
const UNOPENED_KEPT: usize = 128;
const UNOPENED_BYTES: usize = 1024 * 1024;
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
}

impl Held {
    /// The id its line has while it is unopened. Its place in its inbox, and
    /// never the id its header claims: an unproven header must not take the
    /// place of a message that stands.
    pub(super) fn line_id(&self) -> String {
        let inbox = if self.retained { "account" } else { "game" };
        format!("unopened-{inbox}-{}", self.seq)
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
        let id = msg.line_id();
        if self.contacts.is_blocked(&msg.from.tag) || !self.state.forgotten.keeps(conv, msg.at) {
            return;
        }
        let new = self.state.seen.insert(id.clone(), msg.at).is_none();
        self.dirty |= new;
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
        if why.wants_keys() && !self.unopened.iter().any(|held| held.line_id() == id) {
            self.unopened.push(msg.clone());
            self.unopened_ask = (now_ms + FIRST_ASK_MS, 0);
            let mut bytes: usize = self.unopened.iter().map(Held::bytes).sum();
            while self.unopened.len() > UNOPENED_KEPT || bytes > UNOPENED_BYTES {
                bytes -= self.unopened.remove(0).bytes();
            }
        }
    }

    /// Takes the line of an unopened message away: it opened, or its sender
    /// is not heard any more.
    pub(super) fn drop_unopened(&mut self, msg: &Held) {
        let id = msg.line_id();
        self.unopened.retain(|held| held.line_id() != id);
        if let Ok(conv) = msg.conv.parse::<Conv>()
            && let Some(entry) = self.convs.iter_mut().find(|c| c.id == conv)
        {
            entry.remove_line(&id);
        }
    }

    /// Keys came: whoever's messages did not open is tried again.
    pub(super) fn retry_unopened(
        &mut self,
        now_ms: u64,
        rng: &mut dyn Entropy,
        out: &mut Vec<Effect>,
    ) {
        let original = self.game_keys_active;
        for msg in self.unopened.clone() {
            self.select_key_scope(!msg.retained);
            let known = self.known_device(&msg.from.tag, &msg.from.device).is_some();
            if known && !self.is_fetching(&msg.from.tag) {
                self.receive(msg, true, now_ms, rng, out);
            }
        }
        self.select_key_scope(original);
    }

    /// Asks again for the keys messages lack: at once for one still held whose
    /// request nobody answered, and later each time for the unopened.
    pub(super) fn ask_for_unopened(&mut self, now_ms: u64, out: &mut Vec<Effect>) {
        if self.link != Link::Welcomed {
            return;
        }
        let mut lacking = self.held.clone();
        let (at, asked) = self.unopened_ask;
        if !self.unopened.is_empty() && now_ms >= at {
            let wait = (FIRST_ASK_MS << asked.min(8)).min(LONGEST_ASK_MS);
            self.unopened_ask = (now_ms + wait, asked.saturating_add(1));
            lacking.extend(self.unopened.iter().cloned());
        }
        let original = self.game_keys_active;
        for msg in lacking {
            self.select_key_scope(!msg.retained);
            self.request_keys(std::slice::from_ref(&msg.from.tag), out);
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
