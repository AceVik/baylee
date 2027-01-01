//! Sending: who a conversation goes to, sealing, the queue and what the
//! gateway answers.

#[allow(clippy::wildcard_imports)] // the machine's own vocabulary
use super::*;

/// Why a line cannot be sealed now.
enum Hindrance {
    /// It waits, perhaps for the keys of these.
    Wait(Wait, Vec<String>),
    /// It never can be, and says why.
    Fail(ChatPhrase),
}

impl Social {
    /// Personal destinations where the client may offer a file after a successful list.
    pub fn media_allowed(&self, conv: &ConvId) -> bool {
        if !self.account_transport || self.me.guest || self.removed {
            return false;
        }
        match conv {
            Conv::Dm { a, b } if a == &self.me.tag || b == &self.me.tag => {
                let other = if a == &self.me.tag { b } else { a };
                self.contacts.is_friend(other) && !self.contacts.is_blocked(other)
            }
            Conv::Group { id } => self.contacts.group(id).is_some_and(|g| {
                g.members.iter().any(|m| m.person.tag == self.me.tag)
                    && g.members
                        .iter()
                        .all(|m| !self.contacts.is_blocked(&m.person.tag))
            }),
            _ => false,
        }
    }

    // ---- sending ----

    /// Whether this message can still be sent or retried. Transports may discard
    /// cached ciphertext only after its request has left this queue.
    #[must_use]
    pub fn has_pending_message(&self, id: &str) -> bool {
        self.outbox.iter().any(|pending| pending.key.id == id)
    }

    /// The member tags of a conversation this account may write to now,
    /// itself included; `None` when it may not. A table's members are
    /// checked against the roster drawn (§5.4).
    pub(super) fn members(&self, id: &ConvId) -> Option<Vec<String>> {
        let me = self.me.tag.clone();
        let mut tags: Vec<String> = match id {
            Conv::Global => vec![me.clone()],
            Conv::Dm { a, b } => {
                if *a != me && *b != me {
                    return None;
                }
                vec![a.clone(), b.clone()]
            }
            Conv::Group { id } => {
                let group = self.contacts.group(id)?;
                group.members.iter().map(|m| m.person.tag.clone()).collect()
            }
            Conv::Table { game } | Conv::Team { game, .. } => {
                let table = self
                    .table
                    .as_ref()
                    .filter(|t| t.game == *game && !t.watching)?;
                let team = match id {
                    Conv::Team { team, .. } => Some(*team),
                    _ => None,
                };
                if team.is_some() && table.my_team != team {
                    return None;
                }
                let conv = self.conversation(id)?;
                conv.members
                    .iter()
                    .filter(|m| m.tag == me || table.seats(&m.tag, team))
                    .map(|m| m.tag.clone())
                    .collect()
            }
        };
        if !tags.contains(&me) {
            tags.push(me);
        }
        tags.sort();
        tags.dedup();
        Some(tags)
    }

    /// Members the gateway lists that the roster doesn't show.
    fn off_roster(&self, id: &ConvId) -> Vec<Person> {
        let (Some(table), Some(conv)) = (self.table.as_ref(), self.conversation(id)) else {
            return Vec::new();
        };
        let team = match id {
            Conv::Team { team, .. } => Some(*team),
            Conv::Table { .. } => None,
            _ => return Vec::new(),
        };
        conv.members
            .iter()
            .filter(|m| m.tag != self.me.tag && !table.seats(&m.tag, team))
            .cloned()
            .collect()
    }

    pub(super) fn send(
        &mut self,
        conv: &ConvId,
        body: Body,
        now_ms: u64,
        rng: &mut dyn Entropy,
        out: &mut Vec<Effect>,
    ) {
        if *conv == Conv::Global && body.holds_replay_link() {
            self.answer(ChatPhrase::SendNotAllowed, Vec::new(), now_ms);
            return;
        }
        let Some(_) = self.members(conv) else {
            self.answer(ChatPhrase::SendNotAllowed, Vec::new(), now_ms);
            return;
        };
        let strays = self.off_roster(conv);
        if !strays.is_empty() {
            self.notice(conv, ChatPhrase::RosterMismatch, Vec::new(), now_ms);
        }
        let at = self.service_time(now_ms);
        let key = LineKey {
            conv: conv.clone(),
            id: sealing::uuid_v7(at, rng),
        };
        self.put_own_line(&key, at, body.kept(), false);
        if let Conv::Group { id } = conv {
            self.last_group = Some(id.clone());
        }
        self.enqueue(key, body);
        self.pump(now_ms, rng, out);
    }

    /// Seals and sends every send that can go now.
    pub(super) fn pump(&mut self, now_ms: u64, rng: &mut dyn Entropy, out: &mut Vec<Effect>) {
        if !self.account_transport {
            self.pump_scope(now_ms, rng, out);
            return;
        }
        let original = self.game_keys_active;
        let (game, personal): (Vec<_>, Vec<_>) = std::mem::take(&mut self.outbox)
            .into_iter()
            .partition(|pending| super::scope::game(&pending.key.conv));
        self.outbox = personal;
        self.select_key_scope(false);
        self.pump_scope(now_ms, rng, out);
        let personal = std::mem::replace(&mut self.outbox, game);
        self.select_key_scope(true);
        self.pump_scope(now_ms, rng, out);
        self.outbox.extend(personal);
        self.outbox.sort_by_key(|pending| pending.req);
        self.select_key_scope(original);
    }

    fn pump_scope(&mut self, now_ms: u64, rng: &mut dyn Entropy, out: &mut Vec<Effect>) {
        let mut missing: BTreeSet<String> = BTreeSet::new();
        let mut failed: Vec<(usize, ChatPhrase)> = Vec::new();
        for i in 0..self.outbox.len() {
            // Whatever else a line waits for may have come meanwhile.
            if matches!(self.outbox[i].wait, Wait::Answer | Wait::Retry(..)) {
                continue;
            }
            if self.must_look_first(i, now_ms) {
                self.outbox[i].wait = Wait::Link;
                continue;
            }
            let conv = self.outbox[i].key.conv.clone();
            let gone = if self.outbox[i].body.media().is_some() && !self.media_allowed(&conv) {
                Some(ChatPhrase::SendNotAllowed)
            } else if conv == Conv::Global {
                self.pump_global(i, out)
            } else {
                match self.readers(&conv, now_ms, out) {
                    Ok(readers) => self.pump_sealed(i, &readers, now_ms, rng, out),
                    Err(Hindrance::Wait(wait, lacking)) => {
                        self.outbox[i].wait = wait;
                        missing.extend(lacking);
                        None
                    }
                    Err(Hindrance::Fail(phrase)) => Some(phrase),
                }
            };
            if let Some(phrase) = gone {
                failed.push((i, phrase));
            }
        }
        for (i, phrase) in failed.into_iter().rev() {
            let p = self.outbox.remove(i);
            self.fail(&p.key, phrase, now_ms);
        }
        let missing: Vec<String> = missing.into_iter().collect();
        self.request_keys(&missing, out);
        self.tell_waits();
    }

    /// The tags a line in `conv` can be sealed for now, or what it waits for.
    fn readers(
        &mut self,
        conv: &ConvId,
        now_ms: u64,
        out: &mut Vec<Effect>,
    ) -> Result<Vec<String>, Hindrance> {
        if matches!(conv, Conv::Group { .. } | Conv::Dm { .. }) && !self.contacts_heard {
            // A group's members come with the account's contacts, and whom
            // the player blocked, here or on another computer.
            return Err(Hindrance::Wait(Wait::Link, Vec::new()));
        }
        let Some(mut tags) = self.members(conv) else {
            return Err(Hindrance::Fail(ChatPhrase::SendNotAllowed));
        };
        // The line may have waited for weeks, and the block may have been
        // made on another computer.
        if conv
            .partner(&self.me.tag)
            .is_some_and(|tag| self.contacts.is_blocked(tag))
        {
            return Err(Hindrance::Fail(ChatPhrase::SendNotAllowed));
        }
        let table = matches!(conv, Conv::Table { .. } | Conv::Team { .. });
        if table && !self.linked(conv) {
            return Err(Hindrance::Wait(Wait::Link, Vec::new()));
        }
        // A table whose member list hasn't come yet (just sat down): wait
        // for `Members` rather than seal for nobody.
        if table && self.conversation(conv).is_none_or(|c| c.members.is_empty()) {
            return Err(Hindrance::Wait(Wait::Link, Vec::new()));
        }
        let lacking: Vec<String> = tags
            .iter()
            .filter(|tag| !self.keys_fresh(tag))
            .cloned()
            .collect();
        if !lacking.is_empty() {
            return Err(Hindrance::Wait(Wait::Keys, lacking));
        }
        if table {
            self.leave_out_chatless(conv, &mut tags, now_ms);
        } else if !self.chatless(&tags).is_empty() {
            // A direct message or group would reach no one else: it waits for
            // their first device, says so ([`Social::line_status`]) and asks
            // again meanwhile ([`Social::look_again`]).
            return Err(Hindrance::Wait(Wait::NoChat, Vec::new()));
        }
        if self.trusted_own_devices.is_some() && !self.keys_confirmed(&self.me.tag) {
            // This account's own devices at the game gateway, under Central's
            // whitelist: no click can widen that, so they wait only while old
            // devices are being removed there, and the send fails visibly
            // once nothing more can be done.
            self.prune_own_game_devices(out);
            return Err(if self.this_run.pruning.is_empty() {
                Hindrance::Fail(ChatPhrase::SendFailed)
            } else {
                Hindrance::Wait(Wait::Keys, Vec::new())
            });
        }
        let others = tags.iter().filter(|tag| **tag != self.me.tag);
        if others.into_iter().any(|tag| !self.keys_confirmed(tag)) {
            // Somebody the player verified by hand has new keys: theirs to
            // agree to, with the answer right there ([`Social::key_ask`]).
            return Err(Hindrance::Wait(Wait::Verification, Vec::new()));
        }
        if !self.linked(conv) {
            return Err(Hindrance::Wait(Wait::Link, Vec::new()));
        }
        Ok(tags)
    }

    /// Seals the queue's `i`th for everybody in `readers` and hands it over;
    /// why it cannot go, when it never can.
    fn pump_sealed(
        &mut self,
        i: usize,
        readers: &[String],
        now_ms: u64,
        rng: &mut dyn Entropy,
        out: &mut Vec<Effect>,
    ) -> Option<ChatPhrase> {
        self.head(i, now_ms);
        let devices: Vec<&super::super::keys::CachedDevice> = readers
            .iter()
            .filter_map(|t| self.state.keys.get(t))
            .flat_map(|k| k.devices.iter())
            .collect();
        let p = &self.outbox[i];
        let sealed = match sealing::seal_for(&self.device, &p.hdr, &p.body, &devices, rng) {
            Ok(sealed) => sealed,
            Err(SealFault::TooLarge) => return Some(ChatPhrase::SendTooLarge),
            Err(SealFault::Key) => return Some(ChatPhrase::SendRefused),
        };
        let step = Step::Leaves {
            req: p.req,
            kind: ConvKind::of(&p.key.conv),
            devices: devices.len(),
        };
        out.push(Effect::Up(sealed.frame(p.req, &p.key.conv.to_string())));
        self.outbox[i].wait = Wait::Answer;
        self.step(step);
        None
    }

    /// Sends the queue's `i`th, a line of the lobby channel, which is not
    /// sealed; why it cannot go, when it never can.
    fn pump_global(&mut self, i: usize, out: &mut Vec<Effect>) -> Option<ChatPhrase> {
        if !self.linked(&Conv::Global) {
            self.outbox[i].wait = Wait::Link;
            return None;
        }
        let pending = &self.outbox[i];
        let body = serde_json::to_string(&pending.body)
            .ok()
            .filter(|body| body.len() <= baylee_protocol::social::MAX_BODY_BYTES);
        let Some(body) = body else {
            return Some(ChatPhrase::SendTooLarge);
        };
        out.push(Effect::Up(Up::Global {
            req: pending.req,
            id: pending.key.id.clone(),
            body,
        }));
        self.outbox[i].wait = Wait::Answer;
        None
    }

    /// Table members with no chat device at this gateway (chat turned off,
    /// or an installation that never set it up there) can read nothing at
    /// the table. They are left out of a send, which goes to the others, and
    /// the table says so once per member and run. A gateway that hides a
    /// member's devices keeps the message from that member only, as leaving
    /// them out of the member list would; it reaches no one else.
    fn leave_out_chatless(&mut self, conv: &ConvId, tags: &mut Vec<String>, now_ms: u64) {
        let chatless = self.chatless(tags);
        self.say_chatless(conv, &chatless, ChatPhrase::NoChatHere, now_ms);
        tags.retain(|tag| !chatless.contains(tag));
    }

    /// The others among `tags` whose keys list no device.
    pub(super) fn chatless(&self, tags: &[String]) -> Vec<String> {
        tags.iter()
            .filter(|tag| {
                **tag != self.me.tag
                    && self
                        .state
                        .keys
                        .get(tag)
                        .is_some_and(|keys| keys.devices.is_empty())
            })
            .cloned()
            .collect()
    }

    fn say_chatless(
        &mut self,
        conv: &ConvId,
        chatless: &[String],
        phrase: ChatPhrase,
        now_ms: u64,
    ) {
        for tag in chatless {
            if self
                .this_run
                .told_chatless
                .insert((conv.to_string(), tag.clone()))
            {
                let person = self.person_of(tag);
                let name = self.shown_name(&person);
                self.notice(conv, phrase, vec![name], now_ms);
            }
        }
    }

    pub(super) fn fail(&mut self, key: &LineKey, phrase: ChatPhrase, _now_ms: u64) {
        self.step(Step::Failed {
            kind: ConvKind::of(&key.conv),
            phrase,
        });
        if let Some(conv) = self.convs.iter_mut().find(|c| c.id == key.conv)
            && let Some(line) = conv.line_mut(&key.id)
        {
            line.state = LineState::Failed;
            line.failure = Some(phrase);
        }
        self.dirty = true;
        self.bump();
    }

    pub(super) fn sent(
        &mut self,
        req: u32,
        id: &str,
        at: u64,
        rng: &mut dyn Entropy,
        out: &mut Vec<Effect>,
    ) {
        let Some(i) = self.outbox.iter().position(|p| p.req == req) else {
            return;
        };
        if self.outbox[i].key.id != id {
            return;
        }
        let p = self.outbox.remove(i);
        self.step(Step::Taken { req });
        self.dirty = true;
        if self.state.seen.insert(p.key.id.clone(), at).is_some() {
            // Its own copy came from the inbox before this answer: it stands
            // there already, and its record is written.
            return;
        }
        let Some(conv) = self.convs.iter_mut().find(|c| c.id == p.key.conv) else {
            return;
        };
        let Some(mut line) = conv.line(&p.key.id).cloned() else {
            return;
        };
        // A send receipt confirms service acceptance, not delivery to a
        // reader. Neither an archive restore nor a self-echo plays this.
        let sound = conv.kind() == ConvKind::Global
            || self
                .prefs
                .notices
                .of(notify::notice_of(conv.kind(), false))
                .sounds();
        if line.state == LineState::Pending && sound && !conv.muted && !self.quiet {
            out.push(Effect::Sound(ChatCue::Sent));
        }
        line.state = LineState::Final;
        line.at = at;
        conv.insert(line.clone());
        let record = Record {
            id: p.key.id.clone(),
            at,
            from: Person {
                tag: self.me.tag.clone(),
                handle: self.me.handle.clone(),
                guest: self.me.guest,
            },
            mine: true,
            body: p.body.kept(),
            evidence: None,
            unchecked: false,
        };
        self.append_history(&p.key.conv, &record, rng, out);
        if p.body.invitation().is_some()
            && let Some(friend) = p.key.conv.partner(&self.me.tag)
        {
            let handle = self.person_of(friend).handle;
            self.tell_the_inviter(ChatPhrase::Invited, handle, at, out);
        }
    }

    pub(super) fn refused(
        &mut self,
        req: u32,
        why: Why,
        now_ms: u64,
        rng: &mut dyn Entropy,
        out: &mut Vec<Effect>,
    ) {
        let Some(i) = self.outbox.iter().position(|p| p.req == req) else {
            return;
        };
        self.step(Step::Refused { req, why });
        let phrase = match why {
            Why::Devices => {
                if self.outbox[i].reseals < MAX_RESEALS {
                    self.outbox[i].reseals += 1;
                    self.outbox[i].wait = Wait::Keys;
                    let conv = self.outbox[i].key.conv.clone();
                    let tags = self.members(&conv).unwrap_or_default();
                    // Fetched again, not forgotten: the cache keeps the old
                    // set, so the answer's diff says what changed (§4.5) and
                    // a verified mark drops only if the devices did.
                    self.stale.extend(tags);
                    if self.game_keys_active {
                        // It may name a device of this account that no key
                        // directory shows ([`Social::list_own_game_devices`]).
                        self.list_own_game_devices(out);
                    }
                    self.pump(now_ms, rng, out);
                    return;
                }
                ChatPhrase::SendFailed
            }
            Why::Rate => {
                self.outbox[i].put_off(Delay::Busy, now_ms);
                return;
            }
            Why::Stale => {
                self.renew_header(req, now_ms);
                self.pump(now_ms, rng, out);
                return;
            }
            Why::Duplicate => {
                // The gateway already holds this id: an earlier attempt got
                // through before the link dropped.
                let key = self.outbox[i].key.clone();
                let at = self
                    .conversation(&key.conv)
                    .and_then(|conv| conv.line(&key.id))
                    .map_or(now_ms, |line| line.at);
                self.sent(req, &key.id, at, rng, out);
                return;
            }
            Why::NotMember => ChatPhrase::SendNotAllowed,
            Why::TooLarge => ChatPhrase::SendTooLarge,
            Why::RecipientFull => ChatPhrase::SendRecipientFull,
            Why::Off => ChatPhrase::ChatOff,
            Why::Protocol | Why::Device | Why::BadSealed => ChatPhrase::SendRefused,
        };
        let p = self.outbox.remove(i);
        self.fail(&p.key, phrase, now_ms);
    }

    pub(super) fn append_history(
        &mut self,
        conv: &ConvId,
        record: &Record,
        rng: &mut dyn Entropy,
        out: &mut Vec<Effect>,
    ) {
        if self.prefs.history_days == 0 || self.removed {
            return;
        }
        self.a_table_spoke(conv);
        let vault_key = *self.device.vault_key();
        if let Some(framed) = history::seal_record(&vault_key, conv, record, rng) {
            out.push(Effect::AppendHistory {
                file: history::file_path(&vault_key, conv),
                record: framed,
            });
        }
    }
}
