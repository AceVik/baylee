//! Receiving: deliveries opened, acknowledged or held, and invites.

#[allow(clippy::wildcard_imports)] // the machine's own vocabulary
use super::*;

impl Social {
    // ---- receiving ----

    #[allow(clippy::too_many_arguments)] // matches Down::Global fields + machine clock/rng/out
    pub(super) fn receive_global(
        &mut self,
        id: &str,
        at: u64,
        from: Person,
        raw_body: &str,
        now_ms: u64,
        rng: &mut dyn Entropy,
        out: &mut Vec<Effect>,
    ) {
        if self.state.seen.contains_key(id)
            || now_ms.saturating_sub(at) > MAX_AGE_MS
            || sealing::uuid_ms(id).is_none()
        {
            return;
        }
        let Some(body) = serde_json::from_str::<Body>(raw_body)
            .ok()
            .and_then(Body::checked)
            .filter(|b| !b.holds_replay_link() && b.media().is_none())
        else {
            return;
        };
        self.state.seen.insert(id.to_string(), now_ms);
        self.dirty = true;
        if self.contacts.is_blocked(&from.tag) {
            return;
        }
        let conv = Conv::Global;
        let mine = from.tag == self.me.tag;
        let from = Person {
            tag: from.tag,
            handle: super::super::text::clean_name(&from.handle),
            guest: from.guest,
        };
        let mentions_me = !mine && body.mentions_tag(&self.me.tag);
        let ignored = self.state.ignored.contains(&from.tag);
        let key = LineKey {
            conv: conv.clone(),
            id: id.to_string(),
        };
        let (open, read) = (self.in_front(&conv), self.being_read(&conv));
        let entry = self.conv_entry(&conv, now_ms);
        entry.open = true;
        let muted = entry.muted;
        entry.insert(ChatLine {
            key: key.clone(),
            at,
            kind: LineKind::Message {
                from: from.clone(),
                mine,
                body: body.clone(),
            },
            state: LineState::Final,
            hidden: ignored,
            mentions_me,
            failure: None,
            unchecked: false,
        });
        // The public lobby channel is a crowd: its lines count only when
        // they mention this player (owner, 15.12.2026).
        if !(mine || read || ignored) && mentions_me {
            entry.note_unread(&key.id);
        }
        let record = Record {
            id: id.to_string(),
            at,
            from: from.clone(),
            mine,
            body,
            evidence: None,
            unchecked: false,
        };
        self.append_history(&conv, &record, rng, out);
        if !mine {
            self.refresh_candidates();
            let ctx = NotifyContext {
                open,
                read,
                dnd: self.quiet,
                focused: self.focused,
                question_up: self.deciding,
                mention: mentions_me,
            };
            let notify =
                notify::on_line(ConvKind::Global, muted, ignored, &self.prefs.notices, ctx);
            if notify.toast {
                let name = self.shown_name(&from);
                out.push(Effect::Toast(ChatToast {
                    phrase: ChatPhrase::ToastMention,
                    args: vec![name],
                    about: About::Chat(conv),
                    actions: Vec::new(),
                    until_answered: false,
                    line: Some(key),
                }));
            }
            if let Some(cue) = notify.sound {
                out.push(Effect::Sound(cue));
            }
        }
    }

    pub(super) fn receive(
        &mut self,
        msg: Held,
        retried: bool,
        now_ms: u64,
        rng: &mut dyn Entropy,
        out: &mut Vec<Effect>,
    ) {
        let seq = msg.seq;
        let retained = msg.retained;
        if !retained && seq <= self.acked && !retried {
            // Already handled and acked: an at-least-once redelivery.
            return;
        }
        let verdict = self.open_delivery(&msg, retried, now_ms, rng, out);
        match verdict {
            Verdict::Hold => {
                self.hold(msg, out);
                return;
            }
            Verdict::Shown(kind) => {
                self.step(Step::Opened { seq, kind });
                self.drop_unopened(&msg);
            }
            Verdict::Unopened(conv, why) => {
                self.step(Step::Unopened { seq, why });
                self.show_unopened(&msg, &conv, why, now_ms);
            }
            Verdict::Dropped(why) => {
                self.step(Step::Dropped { seq, why });
                self.drop_unopened(&msg);
            }
        }
        self.held.retain(|held| !held.is(&msg));
        if !retained {
            self.high = self.high.max(seq);
        }
    }

    /// Keeps `msg` until its sender's keys are here. So many at once that
    /// they no longer fit pause the inbox until then; nothing is passed over,
    /// since what is not acked comes again.
    fn hold(&mut self, msg: Held, out: &mut Vec<Effect>) {
        if self.held.iter().any(|held| held.is(&msg)) {
            return;
        }
        if let Ok(conv) = msg.conv.parse::<Conv>() {
            let kind = ConvKind::of(&conv);
            self.step(Step::Held { seq: msg.seq, kind });
        }
        let bytes = self.held.iter().fold(msg.bytes(), |total, entry| {
            total.saturating_add(entry.bytes())
        });
        if self.held.len() >= MAX_HELD_DELIVERIES || bytes > MAX_HELD_BYTES {
            self.held_paused = true;
            self.link = Link::Stopped;
            out.push(Effect::Hang);
            return;
        }
        self.held.push(msg);
    }

    pub(super) fn ack(&mut self, out: &mut Vec<Effect>) {
        // Hosts must persist history and this device's replay-suppression state
        // before allowing the gateway to discard a delivery. Central hosts also
        // await the encrypted archive's CAS before executing this final effect.
        if self.dirty || self.removed || self.held_paused {
            return;
        }
        let safe = match self
            .held
            .iter()
            .filter(|h| !h.retained)
            .map(|h| h.seq)
            .min()
        {
            Some(lowest) => lowest.saturating_sub(1).min(self.high),
            None => self.high,
        };
        if safe > self.acked {
            self.acked = safe;
            out.push(Effect::Up(Up::Ack { upto: safe }));
        }
    }

    pub(super) fn retry_held(&mut self, now_ms: u64, rng: &mut dyn Entropy, out: &mut Vec<Effect>) {
        // Every held delivery stays in `held` until it is done, so an ack
        // never passes one still waiting (oldest first, as they came).
        self.held.sort_by_key(|h| h.seq);
        let held = self.held.clone();
        let original = self.game_keys_active;
        for msg in held {
            self.select_key_scope(!msg.retained);
            if !self.is_fetching(&msg.from.tag) {
                self.receive(msg, true, now_ms, rng, out);
            }
        }
        self.select_key_scope(original);
        if self.held_paused && self.held.len() < MAX_HELD_DELIVERIES {
            // The bounded inbox was not acknowledged. Reconnect for a complete
            // replay rather than advancing across discarded frames.
            self.held_paused = false;
            self.held.clear();
            self.high = self.acked;
            self.link = Link::Down;
            out.push(Effect::Dial);
        }
        self.retry_unopened(now_ms, rng, out);
    }

    #[allow(clippy::too_many_lines)]
    fn open_delivery(
        &mut self,
        msg: &Held,
        retried: bool,
        now_ms: u64,
        rng: &mut dyn Entropy,
        out: &mut Vec<Effect>,
    ) -> Verdict {
        let Ok(conv) = msg.conv.parse::<Conv>() else {
            return Verdict::Dropped(Dropping::Conversation);
        };
        // A line goes only where the sender may write: a forged delivery
        // must not open a tab (or a state entry) for a conversation this
        // account isn't in.
        // A retained Central delivery was authorized at send time. Leaving a
        // group must not erase already addressed history. The signed original
        // conversation, pinned sender and own-device wrap are still verified;
        // this grants no membership or permission to send.
        let member = msg.legacy_member
            || (msg.retained && matches!(conv, Conv::Group { .. }))
            || self.may_hear(&conv, &msg.from.tag, now_ms);
        let decoded = match Decoded::read(&msg.conv, &msg.from, &msg.sealed) {
            Ok(decoded) => decoded,
            Err(fault) => {
                let why = if fault == OpenFault::Mismatch {
                    Dropping::Misaddressed
                } else {
                    Dropping::Unreadable
                };
                return if member {
                    Verdict::Unopened(conv, why)
                } else {
                    Verdict::Dropped(why)
                };
            }
        };
        if !member {
            return Verdict::Dropped(Dropping::NotMember);
        }
        if self.contacts.is_blocked(&msg.from.tag) {
            return Verdict::Dropped(Dropping::Blocked);
        }
        // Which keys sign for the sender is the directory's word alone, never
        // the message's: a device it does not name is looked up there, and
        // the message says it cannot be opened when it names it not.
        let me = msg.from.tag == self.me.tag;
        let device = self
            .known_device(&msg.from.tag, &msg.from.device)
            .filter(|(device, _)| {
                !me || self
                    .trusted_own_devices
                    .as_ref()
                    .is_none_or(|keys| keys.contains(&(device.ik, device.dk)))
            });
        let Some((device, pinned)) = device else {
            if self.is_fetching(&msg.from.tag) {
                return Verdict::Hold;
            }
            if !retried && !self.refetched.contains(&msg.from.tag) {
                self.refetched.insert(msg.from.tag.clone());
                self.request_keys(std::slice::from_ref(&msg.from.tag), out);
                return Verdict::Hold;
            }
            return if me {
                // Under this account's name and none of its keys: no message
                // of anybody's.
                Verdict::Dropped(Dropping::UnknownDevice)
            } else {
                Verdict::Unopened(conv, Dropping::UnknownDevice)
            };
        };
        let Ok(opened) = decoded.open(&self.device, &device) else {
            return Verdict::Unopened(conv, Dropping::Sealed);
        };
        let header = &decoded.header;
        // §4.2 step 4: a repeat, or a message too old.
        if self.state.seen.contains_key(&header.id) {
            return Verdict::Dropped(Dropping::Seen);
        }
        if self.service_time(now_ms).saturating_sub(header.ts) > MAX_AGE_MS {
            return Verdict::Dropped(Dropping::TooOld);
        }
        // Nobody can send one like it now, and it could be handed over again
        // once its id is forgotten. With a clock that was not measured yet it
        // may be this computer that is wrong: it is tried again then.
        if header.ts > self.service_time(now_ms) + AHEAD_MS {
            return Verdict::Unopened(conv, Dropping::Ahead);
        }
        if sealing::uuid_ms(&header.id).is_none() {
            return Verdict::Dropped(Dropping::Unreadable);
        }
        // Step 5: the body.
        let Some(mut body) = opened.body.clone().checked() else {
            return Verdict::Unopened(conv, Dropping::Body);
        };
        let media = body.media().is_some();
        if let Some(super::super::Attachment::Media(file)) = &mut body.attachment {
            if msg.retained && !msg.legacy_member {
                file.seq = (!me).then_some(msg.seq);
            } else {
                body.attachment = None;
            }
        }
        if body.missed_call().is_some() && !matches!(conv, Conv::Dm { .. }) {
            body.attachment = None;
        }
        // Step 6, membership, which stops a forwarded message, was checked
        // before anything was opened.
        self.state.seen.insert(header.id.clone(), now_ms);
        self.dirty = true;
        // Said before the player deleted this table's chat, delivered after.
        if !self.state.forgotten.keeps(&conv, msg.at) {
            return Verdict::Dropped(Dropping::Forgotten);
        }
        let mine = me;
        if mine {
            // A send whose answer was lost: the inbox proves it was taken.
            self.outbox.retain(|p| p.key.id != header.id);
        }
        let from = Person {
            tag: msg.from.tag.clone(),
            handle: super::super::text::clean_name(&msg.from.handle),
            guest: msg.from.guest,
        };
        let mentions_me = !mine && body.mentions_tag(&self.me.tag);
        let ignored = self.state.ignored.contains(&from.tag);
        let invite = body
            .invitation()
            .filter(|_| !mine && !ignored)
            .and_then(|to| self.told(&from, &conv, to, &header.id, header.ts.min(msg.at), now_ms));
        // What proves a line to a reader of reports holds all of it, so also the
        // password of the table it invites to: such a line stands without.
        let secret = media
            || body.holds_replay_link()
            || body.invitation().is_some_and(|to| to.key.is_some());
        let body = body.kept();
        let evidence = (!mine && !secret).then(|| Evidence {
            sealed: Delivered {
                hdr: msg.sealed.hdr.clone(),
                n: msg.sealed.n.clone(),
                ct: msg.sealed.ct.clone(),
                epk: msg.sealed.epk.clone(),
                sig: msg.sealed.sig.clone(),
                k: msg.sealed.k.clone(),
            },
            mk: url::encode(&opened.mk[..]),
            body: url::encode(&opened.plain),
        });
        let key = LineKey {
            conv: conv.clone(),
            id: header.id.clone(),
        };
        if let Some(partner) = conv.partner(&self.me.tag)
            && !mine
        {
            self.state.last_whisper = Some(partner.to_string());
            self.state.whisperers.retain(|p| p.tag != from.tag);
            self.state.whisperers.insert(0, from.clone());
            self.state.whisperers.truncate(RECENT_KEPT);
        }
        let kind = ConvKind::of(&conv);
        let (open, read) = (self.in_front(&conv), self.being_read(&conv));
        let entry = self.conv_entry(&conv, now_ms);
        entry.open = true;
        let muted = entry.muted;
        entry.insert(ChatLine {
            key: key.clone(),
            at: msg.at,
            kind: LineKind::Message {
                from: from.clone(),
                mine,
                body: body.clone(),
            },
            state: LineState::Final,
            hidden: ignored,
            mentions_me,
            failure: None,
            unchecked: !pinned && !mine,
        });
        if !(mine || read || ignored) {
            entry.note_unread(&key.id);
        }
        self.evidence.insert(key.clone(), evidence.clone());
        let record = Record {
            id: header.id.clone(),
            at: msg.at,
            from: from.clone(),
            mine,
            body: body.clone(),
            evidence,
            unchecked: !pinned && !mine,
        };
        self.append_history(&conv, &record, rng, out);
        if !mine {
            self.refresh_candidates();
            let ctx = NotifyContext {
                open,
                read,
                dnd: self.quiet,
                focused: self.focused,
                question_up: self.deciding,
                mention: mentions_me,
            };
            let notify = notify::on_line(kind, muted, ignored, &self.prefs.notices, ctx);
            if let Some((at, invite)) = invite {
                // A friend's next message takes the place of the one before.
                self.told.retain(|(_, held)| held.from.tag != from.tag);
                self.contacts
                    .invites
                    .retain(|held| held.gateways() || held.from.tag != from.tag);
                self.told.push((at.clone(), invite.clone()));
                if self.here == Some(at) {
                    // The invitation is the notice of this line.
                    self.invite(invite, out);
                    return Verdict::Shown(kind);
                }
            }
            if notify.toast {
                out.push(Effect::Toast(self.line_toast(
                    &conv,
                    &from,
                    &body,
                    mentions_me,
                    key,
                )));
            }
            if let Some(cue) = notify.sound {
                out.push(Effect::Sound(cue));
            }
        }
        Verdict::Shown(kind)
    }

    /// The toast a line from someone else raises: a mention, a line of a group,
    /// the table or the team, or a whisper (with its text, or without when the
    /// player keeps it quiet).
    fn line_toast(
        &self,
        conv: &ConvId,
        from: &Person,
        body: &Body,
        mentions_me: bool,
        key: LineKey,
    ) -> ChatToast {
        let name = self.shown_name(from);
        let group = match conv {
            Conv::Group { id } => self.contacts.group(id).map(|g| g.name.clone()),
            _ => None,
        };
        let (phrase, args) = if mentions_me {
            (ChatPhrase::ToastMention, vec![name])
        } else if let Some(group) = group {
            (ChatPhrase::ToastGroupLine, vec![name, group])
        } else if let Conv::Table { .. } = conv {
            (ChatPhrase::ToastTableLine, vec![name])
        } else if let Conv::Team { .. } = conv {
            (ChatPhrase::ToastTeamLine, vec![name])
        } else if self.prefs.toast_text {
            (ChatPhrase::ToastWhisper, vec![name, body.preview().text])
        } else {
            (ChatPhrase::ToastWhisperQuiet, vec![name])
        };
        ChatToast {
            phrase,
            args,
            about: About::Chat(conv.clone()),
            actions: Vec::new(),
            until_answered: false,
            line: Some(key),
        }
    }

    /// Files one line from `from` in `conv` as if it had arrived sealed and
    /// opened: unread, with its toast. For the development harness's seed
    /// only (`/seed`'s `arrivals`), which has no keys to seal with; no
    /// history is written.
    #[must_use]
    pub fn file_seeded_line(
        &mut self,
        conv: &ConvId,
        from: &Person,
        text: &str,
        mentions_me: bool,
        at: u64,
        id: &str,
    ) -> Vec<Effect> {
        let body = Body {
            text: text.to_owned(),
            ..Body::default()
        };
        self.seed_body(conv, from, &body, mentions_me, at, id)
    }

    /// File an offline development attachment in the memory-only conversation.
    pub fn file_seeded_body(
        &mut self,
        conv: &ConvId,
        from: &Person,
        body: &Body,
        at: u64,
        id: &str,
    ) {
        if self.me.gateway.is_empty() && body.fits_chat() {
            self.seed_body(conv, from, body, false, at, id);
        }
    }

    fn seed_body(
        &mut self,
        conv: &ConvId,
        from: &Person,
        body: &Body,
        mentions_me: bool,
        at: u64,
        id: &str,
    ) -> Vec<Effect> {
        let key = LineKey {
            conv: conv.clone(),
            id: id.to_owned(),
        };
        let kind = ConvKind::of(conv);
        let (open, read) = (self.in_front(conv), self.being_read(conv));
        let mine = from.tag == self.me.tag;
        let entry = self.conv_entry(conv, at);
        entry.open = true;
        let muted = entry.muted;
        entry.insert(ChatLine {
            key: key.clone(),
            at,
            kind: LineKind::Message {
                from: from.clone(),
                mine,
                body: body.clone(),
            },
            state: LineState::Final,
            hidden: false,
            mentions_me,
            failure: None,
            unchecked: false,
        });
        if !read {
            entry.note_unread(id);
        }
        self.bump();
        let ctx = NotifyContext {
            open,
            read,
            dnd: self.quiet,
            focused: self.focused,
            question_up: self.deciding,
            mention: mentions_me,
        };
        let notify = notify::on_line(kind, muted, false, &self.prefs.notices, ctx);
        let mut out = Vec::new();
        if notify.toast {
            out.push(Effect::Toast(self.line_toast(
                conv,
                from,
                body,
                mentions_me,
                key,
            )));
        }
        out
    }

    /// §4.2 step 6: `conv` is a conversation this account is in now (or a
    /// table that ended within the hour), and `from` is a member of it.
    fn may_hear(&self, conv: &ConvId, from: &str, now_ms: u64) -> bool {
        let me = self.me.tag.as_str();
        match conv {
            Conv::Global => true,
            Conv::Dm { a, b } => (a == me || b == me) && (a == from || b == from),
            Conv::Group { id } => self.contacts.group(id).is_some_and(|g| {
                g.members.iter().any(|m| m.person.tag == from)
                    && g.members.iter().any(|m| m.person.tag == me)
            }),
            Conv::Table { .. } | Conv::Team { .. } => self.conversation(conv).is_some_and(|c| {
                let live = c
                    .ended_at
                    .is_none_or(|t| now_ms.saturating_sub(t) < ENDED_GRACE_MS);
                live && (from == me || c.has_member(from)) && c.has_member(me)
            }),
        }
    }

    /// The invite a line of `from` stands for, written at `written` on the service's
    /// clock, and where it leads: a friend's, said to this player alone, and not older
    /// than an invite gets.
    fn told(
        &self,
        from: &Person,
        conv: &ConvId,
        to: &Invitation,
        id: &str,
        written: u64,
        now_ms: u64,
    ) -> Option<(String, HeldInvite)> {
        let age = self.service_time(now_ms).saturating_sub(written);
        let left = STANDS_MS.checked_sub(age).filter(|left| *left > 0)?;
        (matches!(conv, Conv::Dm { .. }) && self.contacts.is_friend(&from.tag)).then(|| {
            let held = HeldInvite::told(id.to_owned(), from.clone(), to, now_ms + left);
            (to.origin.clone(), held)
        })
    }

    pub(super) fn invite(&mut self, invite: HeldInvite, out: &mut Vec<Effect>) {
        if self.contacts.is_blocked(&invite.from.tag) {
            return;
        }
        let watch = matches!(invite.to, Invited::Watch(_));
        let name = self.shown_name(&invite.from);
        let id = invite.id.clone();
        let (phrase, table) = (invite.asks(), invite.table.clone());
        self.contacts.invites.retain(|i| i.id != id);
        self.contacts.invites.push(invite);
        let asks = ChatToast {
            phrase,
            args: vec![name, table],
            about: About::TableInvite(id.clone()),
            actions: vec![
                (
                    if watch {
                        ToastButton::Watch
                    } else {
                        ToastButton::Join
                    },
                    Intent::AnswerInvite {
                        id: id.clone(),
                        accept: true,
                    },
                ),
                (
                    ToastButton::NotNow,
                    Intent::AnswerInvite {
                        id: id.clone(),
                        accept: false,
                    },
                ),
            ],
            until_answered: true,
            line: None,
        };
        self.raise(Kind::Invitations, asks, out);
    }

    pub(super) fn forget_device(&mut self, out: &mut Vec<Effect>) {
        self.removed = true;
        self.link = Link::Stopped;
        out.push(Effect::Hang);
        out.push(Effect::ForgetSecrets);
        out.push(Effect::DeleteAllLocal);
        out.push(toast(ChatPhrase::ToastDeviceRemoved, vec![]));
        self.convs.clear();
        self.outbox.clear();
    }

    pub(super) fn last_whisperer(&self) -> Option<Person> {
        self.state.last_whisper.as_ref().map(|t| self.person_of(t))
    }
}
