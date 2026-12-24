//! Central's global tasks: renderer-free navigation, explicit consent and retry identity.
use api::{Attempt, Badge, Board, Challenge, Request, Response, TaskProgress, Words};
pub use central_api::challenges as api;

/// Localized calendar and exact score presentation shared by challenge surfaces.
pub mod presentation;

/// A stable control identity, independent of a rebuilt UI tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Recover the owned expedition of a finished/resumed game; never starts play.
    Restore([u8; 16]),
    /// Expedition controls share the same bounded account worker.
    Tower(crate::tower::Action),
    /// Current tasks and account progress.
    Refresh,
    /// Next archive page.
    Older,
    /// Open a task, including one addressed by a website link.
    Select([u8; 16]),
    /// Return to the catalogue.
    Back,
    /// Choose a ranking.
    Board(Board),
    /// Page a ranking, keeping the current board.
    Page(bool),
    /// Begin or resume; a retry retains the reservation identity.
    Play,
    /// Toggle public listing; never implicit in playing.
    Visibility,
    /// Ask before revealing a hint.
    Hint,
    /// Ask before abandoning a started attempt.
    Abandon,
    /// Perform exactly the confirmed operation.
    Confirm,
    /// Dismiss the confirmation.
    Cancel,
    /// Expand or fold the supplied deck list.
    Deck,
    /// Expand scoring, badge and interruption rules locally.
    Rules,
    /// Preview a badge's earning rules and all five cosmetic tiers.
    Badge(api::BadgeKind),
}

/// The consequence the player is asked to accept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Confirmation {
    /// Hints permanently mark this task assisted for this account.
    Hint(u8),
    /// A deliberate abandonment counts as a failure after the host started it.
    Abandon([u8; 16]),
}

/// One bounded worker job. Its serial guards against late replies after navigation.
#[derive(Clone, Debug)]
pub struct Work {
    /// An owned-game context lookup; a definitive refusal means an ordinary calendar game.
    pub restoring: bool,
    /// UI generation; never an authentication identity.
    pub serial: u64,
    /// Ordered Central requests.
    pub requests: Vec<Request>,
    /// An existing attempt to reconnect to, without reserving again.
    pub resume: Option<Attempt>,
    /// Only an explicit Play opens a game.
    pub play: bool,
    append: bool,
    /// The listing this job left, to return to when Central never heard of it.
    listing: Option<bool>,
}

/// Account-bound challenge state, discarded when its Central session changes.
#[expect(
    clippy::struct_excessive_bools,
    reason = "listing consent, deck folding and request freshness are independent UI properties"
)]
pub struct State {
    /// Manually played expedition and permanent tower rewards.
    pub tower: crate::tower::State,
    /// Latest catalogue page(s), bounded to 120 tasks.
    pub catalogue: Vec<Challenge>,
    /// Central's time, refreshed with every public read.
    pub now: i64,
    /// Next older page.
    pub before: Option<i64>,
    /// Selected identity, even while its detail is loading.
    pub selected: Option<[u8; 16]>,
    /// Public selected task.
    pub detail: Option<Challenge>,
    /// Selected ranking.
    pub board: Board,
    /// Current ranking page.
    pub offset: u32,
    /// Current page of standings.
    pub standings: Vec<api::Standing>,
    /// The standings still shown are the board's or page's just left: they
    /// stand, drawn as old, until the answer replaces them, so a ranking
    /// never empties and fills again under its reader.
    pub stale: bool,
    /// Own durable task progress.
    pub personal: Option<TaskProgress>,
    /// Permanent badge tracks.
    pub badges: Vec<Badge>,
    /// At most two Central-owned active attempts.
    pub active: Vec<Attempt>,
    /// Last attempt result, when read directly.
    pub last: Option<Attempt>,
    /// A hint Central has already marked as seen.
    pub hint: Option<Words>,
    /// A second explicit action is needed before a spoiler or abandonment.
    pub confirmation: Option<Confirmation>,
    /// New reservations default to private scores.
    pub listed: bool,
    /// Worker request in flight.
    pub busy: bool,
    /// The blocking request has been out long enough for its controls to say
    /// so. The edge owns the clock and sets it; every new job and every
    /// answer clears it.
    pub slow: bool,
    /// In-flight request is a background refresh of an already-loaded catalogue.
    background: bool,
    /// Retry is offered without pretending the operation succeeded.
    pub failed: bool,
    /// Whether a first read has completed.
    pub loaded: bool,
    /// Whether the supplied deck text is expanded.
    pub show_deck: bool,
    /// Long explanations are optional; consent stays next to its control.
    pub show_rules: bool,
    /// Locally expanded collection item; never claims an earned reward.
    pub selected_badge: Option<api::BadgeKind>,
    /// Central refused to reserve the selected task because an open attempt
    /// of the same cadence holds the account's slot ([`Self::holder`]).
    held_elsewhere: bool,
    /// The tasks this account is known to have solved.
    solved: std::collections::BTreeSet<[u8; 16]>,
    serial: u64,
    begin: std::collections::BTreeMap<[u8; 16], [u8; 16]>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            tower: crate::tower::State::default(),
            catalogue: Vec::new(),
            now: 0,
            before: None,
            selected: None,
            detail: None,
            board: Board::FirstWin,
            offset: 0,
            standings: Vec::new(),
            stale: false,
            personal: None,
            badges: Vec::new(),
            active: Vec::new(),
            last: None,
            hint: None,
            confirmation: None,
            listed: false,
            busy: false,
            slow: false,
            background: false,
            failed: false,
            loaded: false,
            show_deck: false,
            show_rules: false,
            selected_badge: None,
            held_elsewhere: false,
            solved: std::collections::BTreeSet::new(),
            serial: 0,
            begin: std::collections::BTreeMap::new(),
        }
    }
}

impl State {
    /// Whether this account is known to have solved a task: what its
    /// progress said the last time it was read.
    #[must_use]
    pub fn solved(&self, task: [u8; 16]) -> bool {
        self.solved.contains(&task)
    }

    /// The selected task's resumable attempt.
    #[must_use]
    pub fn attempt(&self) -> Option<&Attempt> {
        self.active
            .iter()
            .find(|attempt| Some(attempt.challenge) == self.selected)
    }

    /// Takes Central's refusal of a reservation as what it means: the
    /// account already holds an open attempt of this cadence at another
    /// task, also one whose day is over (`begin` answers `Conflict`). The
    /// page then names that attempt ([`Self::holder`]) once the account's
    /// progress is read again, where it said only "could not be confirmed"
    /// (QA 07.12.2026: an unstarted reservation at the Daily of 04.12 held
    /// the Daily of 07.12).
    pub fn begin_held(&mut self) {
        self.held_elsewhere = true;
    }

    /// The open attempt holding the slot the selected task's reservation was
    /// refused for, with its task where the calendar has it: another task's
    /// reserved or playing attempt, of the same cadence where both are
    /// known. Played or given up from its own page (`Action::Select`), where
    /// Play resumes it and Abandon ends it.
    #[must_use]
    pub fn holder(&self) -> Option<(&Attempt, Option<&Challenge>)> {
        if !self.held_elsewhere {
            return None;
        }
        let kind = self
            .detail
            .as_ref()
            .map(|task| task.description.period.kind);
        self.active
            .iter()
            .filter(|attempt| Some(attempt.challenge) != self.selected && attempt.state.active())
            .map(|attempt| {
                let task = self
                    .catalogue
                    .iter()
                    .find(|task| task.id == attempt.challenge);
                (attempt, task)
            })
            .find(|(_, task)| match (kind, task) {
                (Some(kind), Some(task)) => task.description.period.kind == kind,
                _ => true,
            })
    }

    /// Whether a blocking worker request is in flight.
    ///
    /// A refresh of an already-loaded catalogue runs in the background so
    /// loaded tiles and navigation stay interactive.
    #[must_use]
    pub fn blocking(&self) -> bool {
        self.busy && !self.background
    }

    /// Whether the request in flight is a re-read of a page that stands.
    #[must_use]
    pub fn rereading(&self) -> bool {
        self.busy && self.background
    }

    /// Whether the selected task's own progress is still on its way: the
    /// page holds its place rather than leave it out.
    #[must_use]
    pub fn awaiting_personal(&self) -> bool {
        self.personal.is_none() && self.blocking()
    }

    /// What the calendar and a task's page draw of Central's answers.
    ///
    /// A re-read that leaves it equal changed nothing a player can see, so
    /// the edge need not draw the page again.
    #[must_use]
    pub fn sight(&self) -> Sight {
        Sight {
            live: self
                .catalogue
                .iter()
                .map(|task| task.description.period.live_at(self.now))
                .collect(),
            open: self
                .detail
                .as_ref()
                .is_some_and(|task| self.now < task.description.period.ends_at),
            catalogue: self.catalogue.clone(),
            before: self.before,
            detail: self.detail.clone(),
            standings: self.standings.clone(),
            personal: self.personal.clone(),
            badges: self.badges.clone(),
            active: self.active.clone(),
            hint: self.hint.clone(),
            listed: self.listed,
            stale: self.stale,
            failed: self.failed,
            loaded: self.loaded,
        }
    }

    /// Prepare one action. The edge supplies a fresh `UUIDv7` only when Play needs one.
    pub fn act(&mut self, action: Action, request_id: [u8; 16]) -> Option<Work> {
        if self.blocking() || (self.busy && action == Action::Refresh) {
            return None;
        }
        if self.confirmation.is_some()
            && !matches!(action, Action::Confirm | Action::Cancel | Action::Back)
        {
            return None;
        }
        let mut requests = Vec::new();
        let mut resume = None;
        let mut play = false;
        let mut append = false;
        let mut listing = None;
        let background = action == Action::Refresh && self.loaded;
        match action {
            Action::Restore(game) => return Some(self.restore(game)),
            Action::Tower(action) => return self.tower_work(action, request_id),
            Action::Back
            | Action::Cancel
            | Action::Deck
            | Action::Rules
            | Action::Badge(_)
            | Action::Hint
            | Action::Abandon => {
                self.aside(action);
                return None;
            }
            Action::Confirm => match self.confirmation.take()? {
                Confirmation::Hint(level) => requests.push(Request::Hint {
                    challenge: self.selected?,
                    level,
                }),
                Confirmation::Abandon(attempt) => requests.push(Request::Abandon { attempt }),
            },
            Action::Play => {
                play = true;
                (resume, requests) = self.reservation(request_id)?;
            }
            Action::Visibility => {
                requests.push(Request::Visibility {
                    challenge: self.selected?,
                    listed: !self.listed,
                });
                // The switch answers the press at once; an answer that
                // never comes puts it back (`receive`).
                listing = Some(self.listed);
                self.listed = !self.listed;
            }
            Action::Select(id) => self.select(Some(id)),
            Action::Board(board) => {
                let moved = self.board != board || self.offset != 0;
                self.board = board;
                self.offset = 0;
                self.stale = moved && !self.standings.is_empty();
            }
            Action::Page(forward) => {
                let from = self.offset;
                self.page(forward);
                self.stale = self.offset != from && !self.standings.is_empty();
            }
            Action::Older => {
                let before = self.before?;
                append = true;
                requests.push(Request::Catalogue {
                    before: Some(before),
                });
            }
            Action::Refresh => {
                requests.push(Request::Catalogue { before: None });
                requests.push(Request::Tower {
                    request: self.tower.read(),
                });
            }
        }
        if !play {
            requests.push(Request::Progress);
            if let Some(challenge) = self.selected {
                requests.push(Request::Detail {
                    challenge,
                    board: self.board,
                    offset: self.offset,
                });
                requests.push(Request::Personal { challenge });
            }
        }
        let mut work = self.job(requests, resume, play, append);
        work.listing = listing;
        self.background = background;
        Some(work)
    }

    /// What a press changes here without asking Central anything: the way
    /// back, a fold, a badge looked at, a question put or withdrawn.
    fn aside(&mut self, action: Action) {
        match action {
            Action::Back => {
                self.tower.opened = false;
                self.select(None);
                self.failed = false;
            }
            Action::Cancel => self.confirmation = None,
            Action::Deck => self.show_deck = !self.show_deck,
            Action::Rules => self.show_rules = !self.show_rules,
            Action::Badge(kind) => {
                self.selected_badge = (self.selected_badge != Some(kind)).then_some(kind);
            }
            Action::Hint => {
                if self.selected.is_some()
                    && let Some(personal) = &self.personal
                {
                    let level = personal.hint_level.saturating_add(1).min(2);
                    self.confirmation = Some(Confirmation::Hint(level));
                }
            }
            Action::Abandon => {
                if let Some(attempt) = self.attempt().map(|attempt| attempt.id) {
                    self.confirmation = Some(Confirmation::Abandon(attempt));
                }
            }
            _ => {}
        }
    }

    fn tower_work(&mut self, action: crate::tower::Action, request_id: [u8; 16]) -> Option<Work> {
        if matches!(
            action,
            crate::tower::Action::Open | crate::tower::Action::Season(_)
        ) {
            self.select(None);
        }
        let work = self.tower.act(action, request_id)?;
        let requests = work
            .requests
            .into_iter()
            .map(|request| Request::Tower { request })
            .collect();
        Some(self.job(requests, work.resume, work.play, false))
    }

    fn restore(&mut self, game: [u8; 16]) -> Work {
        let mut work = self.job(
            vec![Request::Tower {
                request: crate::tower::api::Request::Locate { game },
            }],
            None,
            false,
            false,
        );
        work.restoring = true;
        work
    }

    fn job(
        &mut self,
        requests: Vec<Request>,
        resume: Option<Attempt>,
        play: bool,
        append: bool,
    ) -> Work {
        self.serial = self.serial.wrapping_add(1);
        self.failed = false;
        self.busy = true;
        self.slow = false;
        self.background = false;
        Work {
            restoring: false,
            serial: self.serial,
            requests,
            resume,
            play,
            append,
            listing: None,
        }
    }

    fn page(&mut self, forward: bool) {
        self.offset = if forward {
            (self.offset + 30).min(3000)
        } else {
            self.offset.saturating_sub(30)
        };
    }

    fn select(&mut self, id: Option<[u8; 16]>) {
        self.tower.opened = false;
        self.tower.abandoning = false;
        self.tower.upgrade = None;
        self.selected = id;
        // The calendar already holds what the task asks: its page stands at
        // once, and the answer only adds the rankings and the own progress.
        self.detail = id.and_then(|id| self.catalogue.iter().find(|task| task.id == id).cloned());
        self.personal = None;
        self.hint = None;
        self.last = None;
        self.confirmation = None;
        self.board = Board::FirstWin;
        self.offset = 0;
        self.listed = false;
        self.show_deck = false;
        self.show_rules = false;
        self.selected_badge = None;
        self.held_elsewhere = false;
        self.standings.clear();
        self.stale = false;
    }

    fn reservation(&mut self, request_id: [u8; 16]) -> Option<(Option<Attempt>, Vec<Request>)> {
        let challenge = self.detail.as_ref()?;
        if challenge.withdrawn {
            return None;
        }
        if let Some(attempt) = self.attempt() {
            return Some((Some(attempt.clone()), Vec::new()));
        }
        if self.begin.len() >= 120 && !self.begin.contains_key(&challenge.id) {
            self.failed = true;
            return None;
        }
        // Keep uncertain reservations even when visiting a different task.
        let key = *self.begin.entry(challenge.id).or_insert(request_id);
        Some((
            None,
            vec![Request::Begin {
                challenge: challenge.id,
                request_id: key,
                listed: self.listed,
            }],
        ))
    }

    /// Apply an ordered reply batch. A failed call preserves all last confirmed data.
    /// Successes preceding a later failure are still applied (notably a disclosed hint).
    pub fn receive(&mut self, work: &Work, responses: Vec<Response>, failed: bool) {
        if work.serial != self.serial || !self.busy {
            return;
        }
        let mut heard = false;
        for response in responses {
            match response {
                Response::Tower { response } => {
                    if work.restoring
                        && let crate::tower::api::Response::Run { run } = &*response
                    {
                        self.selected = None;
                        self.tower.opened = true;
                        self.tower.selected = Some(run.season.id);
                    }
                    self.tower.receive(*response);
                }
                Response::Catalogue {
                    now,
                    challenges,
                    before,
                } => {
                    self.now = now;
                    self.before = before;
                    self.loaded = true;
                    if !work.append {
                        self.catalogue.clear();
                    }
                    for task in challenges {
                        if !self.catalogue.iter().any(|old| old.id == task.id) {
                            self.catalogue.push(task);
                        }
                    }
                    if self.catalogue.len() > 120 {
                        self.catalogue.drain(..30);
                    }
                }
                Response::Detail {
                    now,
                    challenge,
                    standings,
                } if Some(challenge.id) == self.selected => {
                    self.now = now;
                    self.detail = Some(challenge);
                    self.standings = standings;
                    self.stale = false;
                }
                Response::Progress { badges, active } => {
                    self.badges = badges;
                    self.active = active;
                }
                Response::Personal { progress } if Some(progress.challenge) == self.selected => {
                    self.listed = progress.listed;
                    if progress.completed_at.is_some() {
                        self.solved.insert(progress.challenge);
                    }
                    self.personal = Some(progress);
                }
                Response::Attempt { attempt } => {
                    self.active.retain(|old| old.challenge != attempt.challenge);
                    if attempt.state.active() {
                        self.active.push(attempt.clone());
                    }
                    self.begin.remove(&attempt.challenge);
                    self.last = Some(attempt);
                }
                Response::Hint { text } => {
                    self.hint = Some(text);
                }
                Response::Updated => heard = true,
                _ => {}
            }
        }
        if let Some(was) = work.listing
            && !heard
        {
            self.listed = was;
        }
        if self.stale {
            // The board or page asked for never came: its place is empty
            // rather than filled with another's scores.
            self.standings.clear();
            self.stale = false;
        }
        self.busy = false;
        self.slow = false;
        self.background = false;
        self.failed = failed;
    }
}

/// What a page draws of Central's answers ([`State::sight`]).
#[derive(Clone, Debug, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "a snapshot of independent facts a page draws, compared and never read"
)]
pub struct Sight {
    catalogue: Vec<Challenge>,
    live: Vec<bool>,
    before: Option<i64>,
    detail: Option<Challenge>,
    open: bool,
    standings: Vec<api::Standing>,
    personal: Option<TaskProgress>,
    badges: Vec<Badge>,
    active: Vec<Attempt>,
    hint: Option<Words>,
    listed: bool,
    stale: bool,
    failed: bool,
    loaded: bool,
}

#[cfg(test)]
mod tests;
