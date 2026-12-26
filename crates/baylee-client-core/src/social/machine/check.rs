//! "Check chat" (`docs/client.md` §"Friends and chat"): the steps a private
//! message takes, each with a real answer, so that a player and whoever reads
//! their report see which one fails.

#[allow(clippy::wildcard_imports)] // the machine's own vocabulary
use super::*;

/// How long a step waits for its service before it counts as unanswered.
const ANSWER_MS: u64 = 20_000;

/// One thing the check looks at, in the order they are shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CheckStep {
    /// The service that carries private messages has this account signed in.
    Service,
    /// The service names this computer among the account's devices.
    Device,
    /// What came can be fetched.
    Inbox,
    /// The chosen person can be written to.
    Keys,
    /// The last line to them.
    Sent,
    /// The last line from them.
    Received,
    /// A message sealed for this computer opens on it.
    Sealing,
    /// The game gateway carries the table's chat, at a table.
    Table,
}

impl CheckStep {
    /// Its name in a report.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Service => "service",
            Self::Device => "device",
            Self::Inbox => "inbox",
            Self::Keys => "keys",
            Self::Sent => "sent",
            Self::Received => "received",
            Self::Sealing => "sealing",
            Self::Table => "table",
        }
    }
}

/// What a step came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finding {
    /// Its service is being asked.
    Asking,
    /// It works.
    Works,
    /// It worked, last at this time (Unix milliseconds).
    At(u64),
    /// There was none yet, which is no fault.
    Never,
    /// It does not work, and what helps; `{0}` is the chosen person.
    Fails(ChatPhrase),
}

/// One run of the check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Check {
    /// The chosen person, by tag.
    pub with: Option<String>,
    /// What each step came to.
    pub findings: BTreeMap<CheckStep, Finding>,
    asked_at: u64,
}

impl Check {
    /// Whether every step has its answer.
    #[must_use]
    pub fn done(&self) -> bool {
        !self.findings.values().any(|f| *f == Finding::Asking)
    }

    /// The first step that does not work.
    #[must_use]
    pub fn fails(&self) -> Option<CheckStep> {
        self.findings
            .iter()
            .find(|(_, finding)| matches!(finding, Finding::Fails(_)))
            .map(|(step, _)| *step)
    }

    fn settle(&mut self, step: CheckStep, finding: Finding) {
        if let Some(found) = self.findings.get_mut(&step)
            && *found == Finding::Asking
        {
            *found = finding;
        }
    }
}

impl Social {
    /// The check the player asked for last.
    #[must_use]
    pub const fn check(&self) -> Option<&Check> {
        self.checking.as_ref()
    }

    /// Whom a check looks at when nobody was chosen: whoever the player
    /// talked with last, else a friend.
    #[must_use]
    pub fn check_partner(&self) -> Option<String> {
        self.convs
            .iter()
            .filter(|conv| conv.kind() == ConvKind::Whisper)
            .filter_map(|conv| {
                let at = conv.lines.last().map_or(0, |line| line.at);
                Some((at, conv.id.partner(&self.me.tag)?))
            })
            .max_by_key(|(at, _)| *at)
            .map(|(_, tag)| tag)
            .or_else(|| self.contacts.friends.first().map(|f| f.person.tag.as_str()))
            .map(str::to_owned)
    }

    /// Starts a check of the way to `with` and back.
    pub(super) fn start_check(
        &mut self,
        with: Option<String>,
        now_ms: u64,
        rng: &mut dyn Entropy,
        out: &mut Vec<Effect>,
    ) {
        let with = with.filter(|tag| *tag != self.me.tag && !self.me.guest);
        let mut findings = BTreeMap::new();
        let linked = self.link == Link::Welcomed;
        findings.insert(
            CheckStep::Service,
            if linked {
                Finding::Works
            } else {
                Finding::Fails(ChatPhrase::CheckNoAnswer)
            },
        );
        findings.insert(CheckStep::Device, Finding::Asking);
        // A gateway pushes what came over the connection that stands or not;
        // an account's service is asked for it.
        findings.insert(
            CheckStep::Inbox,
            if self.account_transport {
                Finding::Asking
            } else if linked {
                Finding::Works
            } else {
                Finding::Fails(ChatPhrase::CheckNoAnswer)
            },
        );
        if let Some(tag) = &with {
            findings.insert(CheckStep::Keys, Finding::Asking);
            let (sent, received) = self.last_lines(tag);
            findings.insert(CheckStep::Sent, sent);
            findings.insert(CheckStep::Received, received);
        }
        findings.insert(CheckStep::Sealing, self.seal_to_myself(now_ms, rng));
        if self.table.as_ref().is_some_and(|table| !table.watching) {
            findings.insert(
                CheckStep::Table,
                if self.game_linked || (linked && !self.account_transport) {
                    Finding::Works
                } else {
                    Finding::Fails(ChatPhrase::HeadTable)
                },
            );
        }
        let mut tags = vec![self.me.tag.clone()];
        tags.extend(with.clone());
        // Asked anew even while an earlier request is out: it may be the one
        // nobody answers.
        for tag in &tags {
            self.fetching.remove(tag);
        }
        self.request_keys(&tags, out);
        if self.account_transport {
            out.push(http(
                HttpTag::CheckInbox,
                Method::Get,
                "/social/inbox".into(),
                Some(serde_json::json!({ "device": self.device.device_id() })),
            ));
        }
        self.checking = Some(Check {
            with,
            findings,
            asked_at: now_ms,
        });
        self.bump();
    }

    /// The service answered for the keys of `tags`.
    pub(super) fn check_keys(&mut self, tags: &[String], status: u16) {
        let Some(mut check) = self.checking.take() else {
            return;
        };
        let answered = (200..300).contains(&status);
        if tags.contains(&self.me.tag) {
            let finding = if !answered {
                Finding::Fails(unanswered(status))
            } else if self.names_this_device() {
                Finding::Works
            } else {
                Finding::Fails(ChatPhrase::CheckDeviceMissing)
            };
            check.settle(CheckStep::Device, finding);
        }
        if let Some(tag) = check.with.clone()
            && tags.contains(&tag)
        {
            let finding = if answered {
                self.writable(&tag)
            } else {
                Finding::Fails(unanswered(status))
            };
            check.settle(CheckStep::Keys, finding);
        }
        self.checking = Some(check);
        self.bump();
    }

    /// The service answered for the inbox.
    pub(super) fn check_inbox(&mut self, status: u16) {
        if let Some(check) = &mut self.checking {
            let finding = if (200..300).contains(&status) {
                Finding::Works
            } else {
                Finding::Fails(unanswered(status))
            };
            check.settle(CheckStep::Inbox, finding);
            self.bump();
        }
    }

    /// Gives up on what nobody answered.
    pub(super) fn check_due(&mut self, now_ms: u64) {
        if let Some(check) = &mut self.checking
            && !check.done()
            && now_ms.saturating_sub(check.asked_at) >= ANSWER_MS
        {
            for finding in check.findings.values_mut() {
                if *finding == Finding::Asking {
                    *finding = Finding::Fails(ChatPhrase::CheckNoAnswer);
                }
            }
            self.bump();
        }
    }

    /// Whether the service's list of this account's devices has this one.
    fn names_this_device(&self) -> bool {
        let me = self.device.device_id();
        self.state
            .keys
            .get(&self.me.tag)
            .is_some_and(|keys| keys.devices.iter().any(|device| device.id == me))
            && self.keys_confirmed(&self.me.tag)
    }

    /// Whether a line to `tag` would go now.
    fn writable(&self, tag: &str) -> Finding {
        let Some(keys) = self.state.keys.get(tag).filter(|_| self.keys_fresh(tag)) else {
            return Finding::Fails(ChatPhrase::SendNotAllowed);
        };
        if keys.devices.is_empty() {
            Finding::Fails(ChatPhrase::NoChatYet)
        } else if keys.requires_confirmation {
            Finding::Fails(ChatPhrase::CheckAsksYou)
        } else {
            Finding::Works
        }
    }

    /// The last own line to `tag` and the last one from them.
    fn last_lines(&self, tag: &str) -> (Finding, Finding) {
        let Some(conv) = Conv::dm(&self.me.tag, tag).and_then(|id| self.conversation(&id)) else {
            return (Finding::Never, Finding::Never);
        };
        let last = |mine: bool| {
            conv.lines.iter().rev().find(|line| match &line.kind {
                LineKind::Message { mine: own, .. } => *own == mine,
                LineKind::Unopened { .. } => !mine,
                _ => false,
            })
        };
        let sent = last(true).map_or(Finding::Never, |line| match line.state {
            LineState::Final => Finding::At(line.at),
            LineState::Pending => Finding::Fails(self.line_status(line).0),
            LineState::Failed => Finding::Fails(line.failure.unwrap_or(ChatPhrase::SendRefused)),
        });
        let received = last(false).map_or(Finding::Never, |line| match &line.kind {
            LineKind::Unopened { phrase, .. } => Finding::Fails(*phrase),
            _ => Finding::At(line.at),
        });
        (sent, received)
    }

    /// Seals a line for this computer alone and opens it again: no service
    /// carries a message from an account to itself.
    fn seal_to_myself(&self, now_ms: u64, rng: &mut dyn Entropy) -> Finding {
        let mut opens = || {
            let me = &self.device;
            let (tag, dev) = (self.me.tag.as_str(), me.device_id());
            let conv = format!("dm:{tag}:{tag}");
            let id = sealing::uuid_v7(now_ms, rng);
            let hdr = sealing::header_bytes(&id, &conv, tag, dev, now_ms);
            let body = Body {
                text: "…".into(),
                ..Body::default()
            };
            let sealed = sealing::seal_for(me, &hdr, &body, &[], rng).ok()?.sealed;
            let from = Sender {
                tag: tag.to_owned(),
                handle: self.me.handle.clone(),
                device: dev.to_owned(),
                guest: self.me.guest,
            };
            let wrap = sealed.wraps.iter().find(|wrap| wrap.d == dev)?;
            let delivered = Delivered {
                hdr: sealed.hdr.clone(),
                n: sealed.n.clone(),
                ct: sealed.ct.clone(),
                epk: sealed.epk.clone(),
                sig: sealed.sig.clone(),
                k: wrap.k.clone(),
            };
            let own = CachedDevice {
                id: dev.to_owned(),
                ik: me.ik(),
                dk: me.dk(),
                label: String::new(),
                added_at: now_ms,
            };
            let read = Decoded::read(&conv, &from, &delivered).ok()?;
            (read.open(me, &own).ok()?.body == body).then_some(())
        };
        if opens().is_some() {
            Finding::Works
        } else {
            Finding::Fails(ChatPhrase::CheckKeysBroken)
        }
    }
}

/// What a service's refusal means to the player.
const fn unanswered(status: u16) -> ChatPhrase {
    match status {
        403 | 401 => ChatPhrase::HeadRefused,
        426 => ChatPhrase::HeadUpdate,
        451 => ChatPhrase::HeadTerms,
        _ => ChatPhrase::CheckNoAnswer,
    }
}
