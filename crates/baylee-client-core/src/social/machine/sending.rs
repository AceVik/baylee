//! Sending: who a conversation goes to, sealing, the queue and what the
//! gateway answers.

#[allow(clippy::wildcard_imports)] // the machine's own vocabulary
use super::*;

impl Social {
    // ---- sending ----

    /// Whether this message can still be sent or retried. Transports may discard
    /// cached ciphertext only after its request has left this queue.
    #[must_use]
    pub fn has_pending_message(&self, id: &str) -> bool {
        self.outbox.iter().any(|pending| pending.key.id == id)
    }

    /// What an outstanding send is waiting for. There is deliberately no
    /// recipient read or delivery state inferred from a server response.
    #[must_use]
    pub fn pending_status(&self, line: &LineKey) -> ChatPhrase {
        match self.outbox.iter().find(|p| &p.key == line).map(|p| p.wait) {
            Some(Wait::Link) => ChatPhrase::ChatOffline,
            Some(Wait::Keys) => ChatPhrase::ChatAwaitKeys,
            Some(Wait::Verification) => ChatPhrase::ChatVerifyKeys,
            Some(Wait::RetryAt(_)) => ChatPhrase::ChatRateRetry,
            Some(Wait::Answer) | None => ChatPhrase::MessagePending,
        }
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
        let Some(_) = self.members(conv) else {
            self.answer(ChatPhrase::SendNotAllowed, Vec::new(), now_ms);
            return;
        };
        let strays = self.off_roster(conv);
        if !strays.is_empty() {
            self.notice(conv, ChatPhrase::RosterMismatch, Vec::new(), now_ms);
        }
        let id = sealing::uuid_v7(now_ms, rng);
        let hdr = sealing::header_bytes(
            &id,
            &conv.to_string(),
            &self.me.tag,
            self.device.device_id(),
            now_ms,
        );
        let key = LineKey {
            conv: conv.clone(),
            id,
        };
        let me = Person {
            tag: self.me.tag.clone(),
            handle: self.me.handle.clone(),
            guest: self.me.guest,
        };
        let entry = self.conv_entry(conv, now_ms);
        entry.open = true;
        entry.insert(ChatLine {
            key: key.clone(),
            at: now_ms,
            kind: LineKind::Message {
                from: me,
                mine: true,
                body: body.clone(),
            },
            state: LineState::Pending,
            hidden: false,
            mentions_me: false,
            failure: None,
        });
        if let Conv::Group { id } = conv {
            self.last_group = Some(id.clone());
        }
        let req = self.next_req;
        self.next_req = self.next_req.wrapping_add(1).max(1);
        self.outbox.push(Pending {
            req,
            key,
            hdr,
            body,
            reseals: 0,
            wait: Wait::Keys,
            told: None,
        });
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
            if self.outbox[i].wait != Wait::Keys && self.outbox[i].wait != Wait::Link {
                continue;
            }
            let conv = self.outbox[i].key.conv.clone();
            if conv == Conv::Global {
                if let Some(why) = self.pump_global(i, out) {
                    failed.push((i, why));
                }
                continue;
            }
            let Some(tags) = self.members(&conv) else {
                failed.push((i, ChatPhrase::SendNotAllowed));
                continue;
            };
            // A table whose member list hasn't come yet (just sat down):
            // wait for `Members` rather than seal for nobody.
            let unlisted = matches!(conv, Conv::Table { .. } | Conv::Team { .. })
                && self
                    .conversation(&conv)
                    .is_none_or(|c| c.members.is_empty());
            if unlisted {
                self.outbox[i].wait = Wait::Keys;
                continue;
            }
            let lacking: Vec<&String> = tags.iter().filter(|t| !self.keys_fresh(t)).collect();
            if !lacking.is_empty() {
                missing.extend(lacking.into_iter().cloned());
                self.outbox[i].wait = Wait::Keys;
                continue;
            }
            let mut tags = tags;
            if matches!(conv, Conv::Table { .. } | Conv::Team { .. }) {
                self.leave_out_chatless(&conv, &mut tags, now_ms);
            }
            let mut unconfirmed: Vec<String> = tags
                .iter()
                .filter(|tag| !self.keys_confirmed(tag))
                .cloned()
                .collect();
            if !unconfirmed.is_empty() {
                // This account's own devices at the game gateway, under
                // Central's whitelist: no click can widen that, so they wait
                // only while old devices are being removed there, and the
                // send fails visibly once nothing more can be done.
                if unconfirmed.contains(&self.me.tag) && self.prunes_own_devices() {
                    // Keys kept from an earlier run were never tidied.
                    self.prune_own_game_devices(out);
                    if self.this_run.pruning.is_empty() {
                        failed.push((i, ChatPhrase::SendFailed));
                        continue;
                    }
                    unconfirmed.retain(|tag| *tag != self.me.tag);
                    if unconfirmed.is_empty() {
                        self.outbox[i].wait = Wait::Keys;
                        continue;
                    }
                }
                // A direct message or group to someone with no chat at all:
                // nothing to verify yet. It waits for their keys, so their
                // first device sends it on to the verification below.
                if self.say_no_chat_yet(&conv, &unconfirmed, now_ms) {
                    self.outbox[i].wait = Wait::Keys;
                    continue;
                }
                // Someone else's devices: the player's to verify. Verifying
                // sends it on; by then the removals have been answered.
                self.say_verification_holds(&conv, &unconfirmed, now_ms);
                self.outbox[i].wait = Wait::Verification;
                continue;
            }
            if self.link != Link::Welcomed {
                self.outbox[i].wait = Wait::Link;
                continue;
            }
            let devices: Vec<&super::super::keys::CachedDevice> = tags
                .iter()
                .filter_map(|t| self.state.keys.get(t))
                .flat_map(|k| k.devices.iter())
                .collect();
            let p = &self.outbox[i];
            match sealing::seal_for(&self.device, &p.hdr, &p.body, &devices, rng) {
                Ok(sealed) => {
                    let step = Step::Leaves {
                        req: p.req,
                        kind: ConvKind::of(&conv),
                        devices: devices.len(),
                    };
                    out.push(Effect::Up(sealed.frame(p.req, &conv.to_string())));
                    self.outbox[i].wait = Wait::Answer;
                    self.step(step);
                }
                Err(SealFault::TooLarge) => failed.push((i, ChatPhrase::SendTooLarge)),
                Err(SealFault::Key) => failed.push((i, ChatPhrase::SendRefused)),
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

    /// Sends the queue's `i`th, a line of the lobby channel, which is not
    /// sealed; why it cannot go, when it never can.
    fn pump_global(&mut self, i: usize, out: &mut Vec<Effect>) -> Option<ChatPhrase> {
        if self.link != Link::Welcomed {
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

    /// Notes what each send waits for, once per wait.
    fn tell_waits(&mut self) {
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

    /// Whether any of `tags` has no chat device at all; the conversation
    /// says so once per person and run. Only a table or team leaves such a
    /// member out: a direct message or group would reach no one else.
    fn say_no_chat_yet(&mut self, conv: &ConvId, tags: &[String], now_ms: u64) -> bool {
        let chatless = self.chatless(tags);
        self.say_chatless(conv, &chatless, ChatPhrase::NoChatYet, now_ms);
        !chatless.is_empty()
    }

    /// The others among `tags` whose keys list no device.
    fn chatless(&self, tags: &[String]) -> Vec<String> {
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

    /// A send held until the player verifies someone's devices says so in
    /// its conversation, once per person and run: a "devices changed" line
    /// comes only with a change this run saw, and a contact kept from an
    /// older client asks for one confirmation with no change at all.
    fn say_verification_holds(&mut self, conv: &ConvId, tags: &[String], now_ms: u64) {
        for tag in tags {
            if self
                .this_run
                .told_verify
                .insert((conv.to_string(), tag.clone()))
            {
                let person = self.person_of(tag);
                let name = self.shown_name(&person);
                self.notice(conv, ChatPhrase::VerifyToSend, vec![name], now_ms);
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
        self.state.seen.insert(p.key.id.clone(), at);
        self.dirty = true;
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
            body: p.body,
            evidence: None,
        };
        self.append_history(&p.key.conv, &record, rng, out);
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
                    self.pump(now_ms, rng, out);
                    return;
                }
                ChatPhrase::SendFailed
            }
            Why::Rate => {
                self.outbox[i].wait = Wait::RetryAt(now_ms + RATE_RETRY_MS);
                return;
            }
            Why::Duplicate => {
                // The gateway already holds this id: an earlier attempt got
                // through before the link dropped.
                let id = self.outbox[i].key.id.clone();
                self.sent(req, &id, now_ms, rng, out);
                return;
            }
            Why::NotMember => ChatPhrase::SendNotAllowed,
            Why::TooLarge | Why::BadSealed => ChatPhrase::SendTooLarge,
            Why::Stale => ChatPhrase::SendStale,
            Why::RecipientFull => ChatPhrase::SendRecipientFull,
            Why::Off => ChatPhrase::ChatOff,
            Why::Protocol | Why::Device => ChatPhrase::SendRefused,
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
