//! The assistant (`docs/client/assistant.md` §"The assistant"; Baylee
//! Central's `central:docs/website/assistant.md`): the player says in
//! words what they want, Central asks a model, and the client shows the
//! checked answer where the player reviews it before anything happens:
//! a filter in the search box, or a table's settings in the
//! Create-table form.
//!
//! Central does the work; the client only sends the player's words and
//! shows the answer (owner, 2.12.2026). This holds what the client knows of
//! it (the offer, the one job an account may have running, the sentence a
//! failure leaves) and what an answer does to a form. The client crate
//! carries the calls and draws it.
//!
//! Nothing here trusts the answer beyond what it was checked for: the SDK
//! holds it to its ask, and [`filter`] reads a search answer once more with
//! this client's own parser, which is the one that will run it.

use crate::cardquery::{self, Key, Value};
mod prints;
pub mod zone;
use crate::i18n::{Lang, Phrase};
use crate::lobby::play::{ClockChoice, ClockPreset, Decks, Kind, TableDraft, clock_label};
use baylee_core::preset::TableMode;
pub use central_api::assistant::room::{
    CardControl, Exchange, RoomAsk, RoomPlan, SeatControl, TableControl,
};
pub use central_api::assistant::steps;
pub use central_api::assistant::{
    Answer, Ask, Cause, DeckAsk, DeckPlan, DeckRow, DeckSource, Declined, Explanation,
    ExplanationAsk, ExplanationLine, Language, LogAnswer, LogAsk, LogCard, LogFinish, LogMark,
    MAX_CHOICE_CHARS, MAX_CHOICES, MAX_NAME_CHARS, MAX_PROMPT_CHARS, MAX_TEXT_CHARS, MarkKind,
    Offer, SearchAsk, SearchPlan, Section, Surface, TableAsk, TableLoops, TablePlan, TableTemplate,
    Task, Tier, TierOffer, one_line,
};
pub use prints::read_with_prints;

/// From how many characters the prompt shows how many it holds.
pub const COUNT_FROM: usize = 360;

/// The language the answer's note is written in.
#[must_use]
pub const fn language(lang: Lang) -> Language {
    match lang {
        Lang::De => Language::De,
        _ => Language::En,
    }
}

/// A tier's name in the segmented control.
#[must_use]
pub const fn tier_phrase(tier: Tier) -> Phrase {
    match tier {
        Tier::Low => Phrase::AssistTierLow,
        Tier::Medium => Phrase::AssistTierMedium,
        Tier::High => Phrase::AssistTierHigh,
    }
}

/// The sentence for an ask Central did not start.
#[must_use]
pub const fn declined(reason: Declined) -> Phrase {
    match reason {
        Declined::NotOffered => Phrase::AssistUnavailable,
        Declined::Running => Phrase::AssistRunning,
        Declined::Exhausted => Phrase::AssistExhausted,
        Declined::Busy => Phrase::AssistBusy,
        // Only the zone dialog can ask about too much.
        Declined::TooLarge => Phrase::ZoneHelpTooMany,
        Declined::Other => Phrase::AssistFailed,
    }
}

/// The sentence for a job that failed.
#[must_use]
pub const fn failed(cause: Cause) -> Phrase {
    match cause {
        Cause::Timeout => Phrase::AssistTimeout,
        Cause::Unreadable => Phrase::AssistUnreadable,
        Cause::NoDeck => Phrase::AssistNoDeck,
        Cause::Unavailable => Phrase::AssistUnavailable,
        Cause::PageRefused
        | Cause::PageDisallowed
        | Cause::PageUnreachable
        | Cause::PageTooLarge
        | Cause::PageNeedsSignIn
        | Cause::Other => Phrase::AssistFailed,
    }
}

/// Where the one job stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Sent; Central has not said whether it started.
    Asking,
    /// Running at Central.
    Running {
        /// Its handle.
        job: [u8; 16],
        /// The longest it takes before it fails.
        within_secs: u16,
        /// Seconds since it started, as Central last said.
        secs: u16,
    },
}

/// The job an account has; Central runs one at a time.
#[derive(Clone, PartialEq, Eq)]
pub struct Job {
    /// What it was asked to do.
    pub task: Task,
    /// The ask, which its answer is checked against.
    pub ask: Ask,
    /// Where it stands.
    pub stage: Stage,
}

/// The player's words stay out of a log and out of dev-control's `/state`.
impl std::fmt::Debug for Job {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Job")
            .field("task", &self.task)
            .field("stage", &self.stage)
            .finish_non_exhaustive()
    }
}

/// The client's side of the assistant, shared by every place that asks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Assistant {
    /// What Central offers; `None` until it said, and when it cannot (no
    /// Central account, a Central without the assistant, Central out of
    /// reach), which shows nothing at all.
    pub offer: Option<Offer>,
    /// The tier the player chose; the quickest offered when they chose none.
    pub tier: Option<Tier>,
    /// The job, while there is one.
    pub job: Option<Job>,
    /// What the last ask of a task came to, until the player types again.
    pub said: Option<(Task, Phrase)>,
}

impl Assistant {
    /// Whether `task` is offered: the place that asks shows its entry.
    #[must_use]
    pub fn offered(&self, task: Task) -> bool {
        self.offer
            .as_ref()
            .is_some_and(|offer| offer.tasks.contains(&task) && !offer.tiers.is_empty())
    }

    /// The tier an ask goes out at: the player's, if it is still offered,
    /// else the quickest that is.
    #[must_use]
    pub fn tier(&self) -> Option<Tier> {
        let tiers = &self.offer.as_ref()?.tiers;
        self.tier
            .filter(|chosen| tiers.iter().any(|offered| offered.tier == *chosen))
            .or_else(|| tiers.first().map(|offered| offered.tier))
    }

    /// Requests left today and the day's number, while something is offered.
    #[must_use]
    pub fn left(&self) -> Option<(u16, u16)> {
        self.offer
            .as_ref()
            .filter(|offer| !offer.tasks.is_empty())
            .map(|offer| (offer.left, offer.daily))
    }

    /// Why `task` cannot be asked now, if it cannot: nothing offered, the
    /// day's requests spent, or a job running.
    #[must_use]
    pub fn hold(&self, task: Task) -> Option<Phrase> {
        if !self.offered(task) {
            return Some(Phrase::AssistUnavailable);
        }
        if self.left().is_some_and(|(left, _)| left == 0) {
            return Some(Phrase::AssistExhausted);
        }
        self.job.as_ref().map(|_| Phrase::AssistRunning)
    }

    /// Whether `task`'s job is out.
    #[must_use]
    pub fn running(&self, task: Task) -> bool {
        self.job.as_ref().is_some_and(|job| job.task == task)
    }

    /// Sends `ask` for `task`: the job is on its way. `false`, and nothing
    /// sent, when it cannot be asked now.
    pub fn ask(&mut self, task: Task, ask: Ask) -> bool {
        if self.hold(task).is_some() {
            return false;
        }
        self.said = None;
        self.job = Some(Job {
            task,
            ask,
            stage: Stage::Asking,
        });
        true
    }

    /// Central started the job.
    pub fn started(&mut self, job: [u8; 16], within_secs: u16) {
        if let Some(out) = &mut self.job {
            out.stage = Stage::Running {
                job,
                within_secs,
                secs: 0,
            };
        }
    }

    /// The job runs, `secs` since it started.
    pub fn pending(&mut self, secs: u16) {
        if let Some(Job {
            stage: Stage::Running { secs: since, .. },
            ..
        }) = &mut self.job
        {
            *since = secs;
        }
    }

    /// The job is over with `sentence`: declined, failed, gone, or Central
    /// out of reach. The job is dropped and the sentence stays with its task.
    pub fn ended(&mut self, sentence: Phrase) {
        if let Some(job) = self.job.take() {
            self.said = Some((job.task, sentence));
        }
    }

    /// The job's answer came, with `left` requests for today: the job is
    /// over and handed back to the place that asked.
    pub fn done(&mut self, left: u16) -> Option<Job> {
        self.said = None;
        if let Some(offer) = &mut self.offer {
            offer.left = left.min(offer.daily);
        }
        self.job.take()
    }

    /// The player called the job off: the handle to drop at Central, if
    /// it had one yet. No sentence: the words stay where they were.
    pub fn cancel(&mut self) -> Option<[u8; 16]> {
        match self.job.take()?.stage {
            Stage::Running { job, .. } => Some(job),
            Stage::Asking => None,
        }
    }

    /// The sentence the last ask of `task` left, until it is cleared.
    #[must_use]
    pub fn said(&self, task: Task) -> Option<Phrase> {
        self.said
            .filter(|(asked, _)| *asked == task)
            .map(|(_, sentence)| sentence)
    }

    /// The player typed again: the sentence goes.
    pub fn unsay(&mut self, task: Task) {
        if self.said(task).is_some() {
            self.said = None;
        }
    }
}

/// What a search answer puts in the box: its filter, when this client's own
/// reading of it knows every key and every value. `None` reads as an
/// answer that was not usable: a key or value the search does not know
/// would narrow the pool to nothing and say nothing.
#[must_use]
pub fn filter(plan: &SearchPlan) -> Option<&str> {
    let query = cardquery::parse(&plan.query);
    let unknown = query
        .terms()
        .iter()
        .any(|term| matches!(term.key, Key::Unknown(_)) || matches!(term.value, Value::Opaque(_)));
    (!query.is_anything() && !unknown).then_some(plan.query.as_str())
}

/// The ask for a search: the player's words, and the box's filter for the
/// words to refine.
#[must_use]
pub fn search_ask(prompt: &str, current: &str) -> Ask {
    Ask::Search(SearchAsk {
        prompt: prompt.trim().to_string(),
        surface: Surface::Pool,
        current: current.trim().to_string(),
    })
}

/// The ask for a deck out of the import's paste, when it fits what Central
/// reads; `None` when it is longer ([`MAX_TEXT_CHARS`]).
#[must_use]
pub fn deck_ask(pasted: &str) -> Option<Ask> {
    let text = pasted.trim();
    (!text.is_empty() && text.chars().count() <= MAX_TEXT_CHARS).then(|| {
        Ask::Deck(DeckAsk {
            prompt: String::new(),
            source: DeckSource::Text {
                text: text.to_string(),
            },
        })
    })
}

/// A deck answer as the import reads one: its rows as a document, which the
/// import dialog shows for the player to take like any other read. A row
/// the stored deck could not hold as written (`Document::validate`) is
/// listed as skipped, by its place in the answer, rather than taken.
#[must_use]
pub fn deck_read(plan: &DeckPlan) -> baylee_deckio::Read {
    use baylee_deckio::{Card, Document, ReadError, Skipped, Zone};
    let mut cards: Vec<(usize, Card)> = plan
        .rows
        .iter()
        .enumerate()
        .map(|(at, row)| {
            let zone = match row.section {
                Section::Main => Zone::Main,
                Section::Side => Zone::Side,
                Section::Commander => Zone::Commander,
            };
            let print = baylee_core::deckrow::PrintChoice {
                set: row.set.as_ref().map(|set| set.to_ascii_uppercase()),
                collector_number: row.number.clone().filter(|_| row.set.is_some()),
                ..Default::default()
            };
            let row = baylee_core::deckrow::Row {
                count: u32::from(row.count),
                name: row.name.trim().to_string(),
                print,
                note: None,
            };
            (at, Card::from_row(zone, row))
        })
        .collect();
    let mut skipped = Vec::new();
    // A name the store refuses is left for the builder to make up.
    let mut name = plan.name.clone().filter(|name| !name.trim().is_empty());
    loop {
        let document = Document {
            name: name.clone(),
            cards: cards.iter().map(|(_, card)| card.clone()).collect(),
            ..Document::default()
        };
        match document.validate() {
            Err(ReadError::Card { at, .. }) if at < cards.len() => {
                let (place, card) = cards.remove(at);
                skipped.push(Skipped {
                    line: place + 1,
                    text: card.name.chars().take(Skipped::SHOWN).collect(),
                });
            }
            Err(ReadError::DeckName) if name.is_some() => name = None,
            _ => return baylee_deckio::Read { document, skipped },
        }
    }
}

/// A field of the Create-table form the assistant may fill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filled {
    /// The type, the decks and the modes, which an answer says in one word.
    Template,
    /// The chairs.
    Players,
    /// Starting life.
    Life,
    /// Free mulligans.
    Mulligans,
    /// The clock.
    Clock,
    /// Whether people may watch.
    Spectators,
    /// The table's name.
    Name,
    /// What happens to a mandatory infinite loop.
    Loops,
}

impl Filled {
    const fn bit(self) -> u8 {
        1 << self as u8
    }
}

/// The fields an answer filled, which the form marks until the player
/// changes them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FilledSet(u8);

impl FilledSet {
    /// Whether `field` was filled.
    #[must_use]
    pub const fn has(self, field: Filled) -> bool {
        self.0 & field.bit() != 0
    }

    /// Marks `field` filled.
    pub const fn insert(&mut self, field: Filled) {
        self.0 |= field.bit();
    }

    /// The player changed `field`: its mark goes.
    pub const fn remove(&mut self, field: Filled) {
        self.0 &= !field.bit();
    }

    /// Whether nothing was filled.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }
}

/// The form as the ask left: what the answer is applied against, so a
/// field the player changed while the job ran keeps the player's value,
/// and the clocks by the position the model was given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableAsked {
    /// The choices.
    pub draft: TableDraft,
    /// The table's name.
    pub name: String,
    /// The clocks listed, by their wire names, in the order sent.
    pub clocks: Vec<String>,
}

impl TableAsked {
    /// The form now, with the clocks it lists.
    #[must_use]
    pub fn new(draft: &TableDraft, name: &str, clocks: &[ClockPreset]) -> Self {
        Self {
            draft: draft.clone(),
            name: name.to_string(),
            clocks: clocks
                .iter()
                .take(MAX_CHOICES)
                .map(|clock| clock.name.clone())
                .collect(),
        }
    }

    /// The ask for `prompt`: the clocks as the player reads them, by
    /// position. No house-AI level is listed: the form seats no house AI,
    /// which is given its chair in the room.
    #[must_use]
    pub fn ask(&self, prompt: &str, lang: Lang, clocks: &[ClockPreset], loop_rules: bool) -> Ask {
        let labels = self
            .clocks
            .iter()
            .map(|name| {
                let label = clocks
                    .iter()
                    .find(|clock| clock.name == *name)
                    .map_or_else(|| name.clone(), |clock| clock_label(lang, clock));
                choice(&label)
            })
            .collect();
        Ask::Table(TableAsk {
            prompt: prompt.trim().to_string(),
            clocks: labels,
            levels: Vec::new(),
            loop_rules,
        })
    }

    /// What `plan` does to the form: each field it decides is written where
    /// the player has not changed it since the ask, and named in the set.
    /// The name comes back on its own, since it is a text field of the
    /// lobby's. A table's password is never in an answer.
    pub fn fill(
        &self,
        plan: &TablePlan,
        draft: &mut TableDraft,
        name: &str,
        clocks: &[ClockPreset],
    ) -> (FilledSet, Option<String>) {
        let mut filled = FilledSet::default();
        let asked = &self.draft;
        // What the player changed while the job ran is read off the form as
        // it stood before the answer, never off a field the answer moved.
        let before = draft.clone();
        if let Some(template) = plan.template
            && before.kind == asked.kind
            && before.rules == asked.rules
            && before.mixed == asked.mixed
        {
            take_template(draft, template);
            // Chairs and life the player set are theirs; what the template
            // says of them stands only where the player left them alone.
            if before.players != asked.players {
                draft.seat(before.players);
            }
            if before.life != asked.life && draft.starts_at(before.life) {
                draft.life = before.life;
            }
            filled.insert(Filled::Template);
        }
        if let Some(players) = plan.players
            && before.players == asked.players
            && draft.kind.game(usize::from(players)).is_some()
        {
            draft.seat(usize::from(players));
            filled.insert(Filled::Players);
        }
        if let Some(life) = plan.life.map(|life| i32::from(life.clamp(1, 999)))
            && before.life == asked.life
            && draft.starts_at(life)
        {
            draft.life = life;
            filled.insert(Filled::Life);
        }
        if let Some(mulligans) = plan.mulligans
            && before.mulligans == asked.mulligans
        {
            draft.mulligans = mulligans.min(7);
            filled.insert(Filled::Mulligans);
        }
        if let Some(rule) = plan.loops
            && before.loop_policy == asked.loop_policy
        {
            use baylee_core::preset::LoopPolicy;
            draft.loop_policy = match rule {
                TableLoops::Off => LoopPolicy::Off,
                TableLoops::Break => LoopPolicy::RunOnceThenBreak,
                TableLoops::Draw => LoopPolicy::CompRulesDraw,
            };
            filled.insert(Filled::Loops);
        }
        if let Some(at) = plan
            .clock
            .and_then(|at| self.clocks.get(usize::from(at)))
            .and_then(|wire| clocks.iter().position(|clock| clock.name == *wire))
            && before.clock == asked.clock
        {
            draft.clock = ClockChoice::Preset(at);
            filled.insert(Filled::Clock);
        }
        if let Some(spectators) = plan.spectators
            && before.spectators == asked.spectators
        {
            draft.spectators = Some(spectators);
            filled.insert(Filled::Spectators);
        }
        let renamed = plan
            .name
            .as_deref()
            .map(str::trim)
            .filter(|new| !new.is_empty() && name == self.name)
            .map(str::to_string);
        if renamed.is_some() {
            filled.insert(Filled::Name);
        }
        (filled, renamed)
    }
}

/// A choice as an ask lists it: one line, within Central's bound.
fn choice(label: &str) -> String {
    label
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(MAX_CHOICE_CHARS)
        .collect()
}

/// What the answer's one word says of the type, the decks and the modes. An
/// answer still names one template where the page asks three questions, since
/// Central and older clients speak that word.
fn take_template(draft: &mut TableDraft, template: TableTemplate) {
    draft.play(Kind::FreeForAll);
    draft.modes.switch(TableMode::FiveLands, false);
    match template {
        TableTemplate::Commander => draft.bring(&Decks::Of("commander".into())),
        TableTemplate::Mixed => draft.bring(&Decks::Mixed),
        TableTemplate::Duel => {
            draft.bring(&Decks::Host);
            draft.life = 20;
            draft.seat(crate::lobby::MIN_CHAIRS);
        }
        TableTemplate::FiveLand => {
            draft.bring(&Decks::Host);
            draft.life = 20;
            draft.modes.switch(TableMode::FiveLands, true);
        }
    }
}

#[cfg(test)]
mod tests;
