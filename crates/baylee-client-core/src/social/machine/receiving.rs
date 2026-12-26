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
            Verdict::Hold(why) => {
                if !self
                    .held
                    .iter()
                    .any(|h| h.seq == seq && h.retained == retained)
                {
                    if let Ok(conv) = msg.conv.parse::<Conv>() {
                        let kind = ConvKind::of(&conv);
                        self.step(Step::Held { seq, kind, why });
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
                return;
            }
            Verdict::Shown(kind) => self.step(Step::Opened { seq, kind }),
            Verdict::Dropped(why) => self.step(Step::Dropped { seq, why }),
        }
        self.held.retain(|h| h.seq != seq || h.retained != retained);
        if !retained {
            self.high = self.high.max(seq);
        }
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
            if !self.fetching.contains(&msg.from.tag) {
                self.receive(msg, true, now_ms, rng, out);
            }
        }
        self.select_key_scope(original);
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
        // A notice goes only where the sender may write: a forged delivery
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
                if member {
                    let phrase = if fault == OpenFault::Mismatch {
                        ChatPhrase::MisaddressedDropped
                    } else {
                        ChatPhrase::MessageDropped
                    };
                    self.notice(&conv, phrase, Vec::new(), now_ms);
                }
                return Verdict::Dropped(if fault == OpenFault::Mismatch {
                    Dropping::Misaddressed
                } else {
                    Dropping::Unreadable
                });
            }
        };
        if !member {
            return Verdict::Dropped(Dropping::NotMember);
        }
        if self.contacts.is_blocked(&msg.from.tag) {
            return Verdict::Dropped(Dropping::Blocked);
        }
        // Known directory changes cannot authenticate a new incoming identity.
        // Retain the previous pins while confirmation is pending, so legitimate
        // old inbox deliveries still open without accepting injected candidates.
        let contact = self.state.keys.get(&msg.from.tag);
        let device = self
            .state
            .keys
            .get(&msg.from.tag)
            .and_then(|k| k.pinned_device(&msg.from.device))
            .filter(|device| {
                msg.from.tag != self.me.tag
                    || self
                        .trusted_own_devices
                        .as_ref()
                        .is_none_or(|keys| keys.contains(&(device.ik, device.dk)))
            })
            .cloned();
        let Some(device) = device else {
            if contact.is_some_and(|keys| {
                keys.device(&msg.from.device).is_some()
                    || keys.pinned_device(&msg.from.device).is_some()
            }) {
                // A device the directory lists but the player has not
                // confirmed: held until they verify, and the conversation
                // says so once per person and run instead of staying empty.
                if msg.from.tag != self.me.tag
                    && self
                        .this_run
                        .told_held
                        .insert((conv.to_string(), msg.from.tag.clone()))
                {
                    let name = self.shown_name(&self.person_of(&msg.from.tag));
                    self.notice(&conv, ChatPhrase::VerifyToRead, vec![name], now_ms);
                }
                return Verdict::Hold(Holding::Verification);
            }
            if !retried && !self.refetched.contains(&msg.from.tag) {
                self.refetched.insert(msg.from.tag.clone());
                self.request_keys(std::slice::from_ref(&msg.from.tag), out);
                return Verdict::Hold(Holding::Keys);
            }
            if self.fetching.contains(&msg.from.tag) {
                return Verdict::Hold(Holding::Keys);
            }
            if member {
                let name = self.shown_name(&self.person_of(&msg.from.tag));
                self.notice(&conv, ChatPhrase::UnknownDevice, vec![name], now_ms);
            }
            return Verdict::Dropped(Dropping::UnknownDevice);
        };
        let Ok(opened) = decoded.open(&self.device, &device) else {
            if member {
                self.notice(&conv, ChatPhrase::MessageDropped, Vec::new(), now_ms);
            }
            return Verdict::Dropped(Dropping::Sealed);
        };
        let header = &decoded.header;
        // §4.2 step 4: a repeat, or a message too old.
        if self.state.seen.contains_key(&header.id) {
            return Verdict::Dropped(Dropping::Seen);
        }
        if now_ms.saturating_sub(header.ts) > MAX_AGE_MS {
            return Verdict::Dropped(Dropping::TooOld);
        }
        if sealing::uuid_ms(&header.id).is_none() {
            return Verdict::Dropped(Dropping::Unreadable);
        }
        // Step 5: the body.
        let Some(body) = opened.body.clone().checked() else {
            if member {
                self.notice(&conv, ChatPhrase::MessageDropped, Vec::new(), now_ms);
            }
            return Verdict::Dropped(Dropping::Body);
        };
        // Step 6: membership — what stops a forwarded message.
        if !member {
            return Verdict::Dropped(Dropping::NotMember);
        }
        self.state.seen.insert(header.id.clone(), now_ms);
        self.dirty = true;
        // Said before the player deleted this table's chat, delivered after.
        if self.contacts.is_blocked(&msg.from.tag) {
            return Verdict::Dropped(Dropping::Blocked);
        }
        if !self.state.forgotten.keeps(&conv, msg.at) {
            return Verdict::Dropped(Dropping::Forgotten);
        }
        let mine = msg.from.tag == self.me.tag;
        let from = Person {
            tag: msg.from.tag.clone(),
            handle: super::super::text::clean_name(&msg.from.handle),
            guest: msg.from.guest,
        };
        let mentions_me = !mine && body.mentions_tag(&self.me.tag);
        let ignored = self.state.ignored.contains(&from.tag);
        let evidence = (!mine).then(|| Evidence {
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

    /// The toast a line from someone else raises: a mention, a group line,
    /// or a whisper (with its text, or without when the player keeps it
    /// quiet).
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
        let key = LineKey {
            conv: conv.clone(),
            id: id.to_owned(),
        };
        let kind = ConvKind::of(conv);
        let (open, read) = (self.in_front(conv), self.being_read(conv));
        let entry = self.conv_entry(conv, at);
        entry.open = true;
        let muted = entry.muted;
        entry.insert(ChatLine {
            key: key.clone(),
            at,
            kind: LineKind::Message {
                from: from.clone(),
                mine: false,
                body: body.clone(),
            },
            state: LineState::Final,
            hidden: false,
            mentions_me,
            failure: None,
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
                &body,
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
