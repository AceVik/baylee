//! What plays an AI account's seat: the one seam between the runner and the
//! mind. The runner signs in, offers, polls Central's work, takes each
//! match's admission, keeps its sessions and shuts down the same way
//! whatever flies the seat; a [`Pilot`] only plays one match's seat over
//! the table link it is handed, to its end.
//!
//! The pilots in this crate play through the bridge ([`fly_bridge`]): the
//! house at a fair level ([`HousePilot`]) and, through their profile, the
//! language models. A pilot outside it (the trained net, which plays its own
//! core over the same link) implements [`Pilot`] the same way. One that
//! cannot go on, because a resumed socket lost observations its memory
//! needs and a snapshot cannot rebuild, says so ([`Piloted::HandOver`]):
//! the runner then plays the rest of the game with its declared house
//! fallback on the same link, which declares itself to the table, so the
//! game's record names the house from there on.

use super::courier::Courier;
use super::{Frozen, RankedLink};
use crate::bridge::{self, PlayOptions, Played};
use crate::deckbuild::facts::Facts;
use crate::deckbuild::work::{Base, Made};
use crate::link::Table;
use crate::mind::Mind;
use crate::seat::{BridgeConfig, Labelled, SeatCore};
use crate::transcript::Transcript;
use anyhow::anyhow;
use baylee_account::ranked::ai::setup::DeckChanges;
use baylee_account::ranked::ai::{AiKind, Settings, league};
use baylee_account::ranked::{Format, League};
use baylee_ai::AIProfile;
use baylee_protocol::v1::SeatMind;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

/// One match's seat, handed to its pilot.
pub struct Seat<'a> {
    /// The way to the table: Central's relay (connect, resume, renewal).
    pub link: &'a mut RankedLink,
    /// The deck the match was made with.
    pub deck: &'a Frozen,
    /// Where the match's questions and answers are kept.
    pub transcript: &'a mut Transcript,
    /// The bridge's pacing (the least think time a person can follow).
    pub play: &'a PlayOptions,
    /// What the account's administrator asks of its language model
    /// (`docs/llm-seat.md` §"The setup at Central"): said after the seat's
    /// own rules, never in their place. A pilot without a language model
    /// has no use for it.
    pub guidance: Option<Arc<str>>,
    /// The way to Central for what the seat has to say while it plays;
    /// `None` where this Central takes nothing of the kind.
    pub courier: Option<Courier>,
}

/// One question to an account's language model outside a match, answered
/// with a text ([`super::league::words`]).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Question {
    /// The model's instructions for it.
    pub system: String,
    /// The question.
    pub text: String,
}

/// A model's answer to a [`Question`].
pub type Asking = Pin<Box<dyn Future<Output = anyhow::Result<String>> + Send>>;

/// How a pilot's flight ended.
#[derive(Debug)]
pub enum Piloted {
    /// It played the seat to the game's end (or to the room's close).
    Played(Box<Played>),
    /// It cannot go on, and says why: the house fallback takes the seat.
    HandOver(String),
}

/// A pilot's flight: one match's seat played out.
pub type Flight<'a> = Pin<Box<dyn Future<Output = anyhow::Result<Piloted>> + Send + 'a>>;

/// A look of an account's language model at one of its decks at Central,
/// between two matches.
#[derive(Clone, Debug)]
pub struct DeckJob {
    /// The deck's format.
    pub format: Format,
    /// The account's league in it, which says how strong a deck it may
    /// build ([`crate::deckbuild::league`]).
    pub league: League,
    /// The deck as it is, and what its games said.
    pub base: Base,
    /// The cards it may exchange now.
    pub most: u8,
    /// What the account's administrator lets it change.
    pub rules: DeckChanges,
    /// What the administrator asks of the model otherwise.
    pub guidance: Option<Arc<str>>,
    /// The host's legality facts.
    pub facts: Facts,
}

/// A model's work on a deck: the changed deck, or the same one where it
/// keeps it.
pub type DeckWork = Pin<Box<dyn Future<Output = anyhow::Result<Made>> + Send>>;

/// What plays an AI account's seats.
pub trait Pilot: Send + Sync {
    /// What the seat says plays it, for the game's record
    /// (`docs/protocol/seats.md` §"Who answers a seat, as it says").
    fn declared(&self) -> SeatMind;

    /// The kind of mind Central's administrator set for the account: the
    /// runner plays an account only with a pilot of its kind.
    fn kind(&self) -> AiKind;

    /// The runner's key for this mind, as Central's administrator set it
    /// for the account (`house:expert`): the runner plays an account only
    /// with the pilot its settings name.
    fn profile(&self) -> String;

    /// Whether it can take a new game now; `Err` says why not, and the
    /// account makes no offer meanwhile (a language model with no access
    /// path left).
    ///
    /// # Errors
    /// Why it cannot.
    fn ready(&self) -> Result<(), String> {
        Ok(())
    }

    /// Whether it flies the account Central's administrator set up as
    /// `settings`: by default its own kind and its own key, exactly.
    fn flies(&self, settings: &Settings) -> bool {
        self.kind() == settings.badge.kind && self.profile() == settings.profile
    }

    /// Hears which model Central gives the account and by which ways, as
    /// often as the setup is read; `None` where it gives none.
    fn follow(&self, seat: Option<&league::Seat>) {
        let _ = seat;
    }

    /// How the ways to the account's own model stand, for a pilot that
    /// follows Central ([`Self::follow`]).
    fn paths(&self) -> Vec<league::PathReport> {
        Vec::new()
    }

    /// Whether the account's model could be asked something outside a match
    /// now ([`Self::ask`]).
    fn asks(&self) -> bool {
        false
    }

    /// Asks the account's model something outside a match; `None` where it
    /// cannot be asked now, or this pilot has no model to ask.
    fn ask(&self, question: Question) -> Option<Asking> {
        let _ = question;
        None
    }

    /// The minds this program could fly on this machine, by profile: what
    /// the administration offers for a new AI.
    fn minds(&self) -> Vec<String> {
        vec![self.profile()]
    }

    /// Has the mind look at one of its decks and change it, where this
    /// pilot's mind does such work: `None` for every other.
    fn change_deck(&self, job: DeckJob) -> Option<DeckWork> {
        let _ = job;
        None
    }

    /// Plays `seat` to the game's end, or hands it over.
    fn fly<'a>(&'a self, seat: Seat<'a>) -> Flight<'a>;
}

/// Plays a seat through any `link` with the bridge: `mind` answers, `house`
/// where it cannot, held to the account's label (a ranked host names its
/// chairs itself), declared as `declared`.
///
/// # Errors
/// When the seat leaves the table or cannot reach it again.
#[allow(clippy::too_many_arguments)]
pub async fn fly_bridge<L: Table>(
    link: &mut L,
    deck: &Frozen,
    transcript: &mut Transcript,
    play: &PlayOptions,
    mind: Arc<dyn Mind>,
    declared: SeatMind,
    house: AIProfile,
    think: Duration,
) -> anyhow::Result<Played> {
    let config = BridgeConfig {
        think,
        house,
        labelled: Labelled::Account,
        ..BridgeConfig::default()
    };
    let core =
        SeatCore::new(config, deck.bridge.list.clone(), mind.disclosure()).with_mind(declared);
    bridge::play(link, core, mind, transcript, play).await
}

/// The house at a fair level: what Central's `house:<level>` names.
#[derive(Clone, Debug)]
pub struct HousePilot {
    level: String,
    profile: AIProfile,
    /// The longest one answer may take.
    pub think: Duration,
}

impl HousePilot {
    /// The house at `level` (`expert`); never `seer`, which reads hidden
    /// cards a seat is never sent ([`crate::house::level`]).
    ///
    /// # Errors
    /// A level the house has not, or one that peeks.
    pub fn new(level: &str) -> anyhow::Result<Self> {
        let profile = crate::house::level(level).map_err(|why| anyhow!(why))?;
        Ok(Self {
            level: level.to_owned(),
            profile,
            think: Duration::from_secs(30),
        })
    }

    /// Its level.
    #[must_use]
    pub fn level(&self) -> &str {
        &self.level
    }

    /// Plays through any `link` (a test's, which cuts the socket).
    ///
    /// # Errors
    /// As [`fly_bridge`].
    pub async fn fly_through<L: Table>(
        &self,
        link: &mut L,
        deck: &Frozen,
        transcript: &mut Transcript,
        play: &PlayOptions,
    ) -> anyhow::Result<Played> {
        let mind = Arc::new(crate::HouseMind::new(self.profile)) as Arc<dyn Mind>;
        fly_bridge(
            link,
            deck,
            transcript,
            play,
            mind,
            self.declared(),
            self.profile,
            self.think,
        )
        .await
    }
}

impl Pilot for HousePilot {
    fn declared(&self) -> SeatMind {
        crate::declare::house(&self.level)
    }

    fn kind(&self) -> AiKind {
        AiKind::House
    }

    fn profile(&self) -> String {
        format!("house:{}", self.level)
    }

    fn minds(&self) -> Vec<String> {
        baylee_account::ranked::ai::setup::HOUSE_MINDS
            .iter()
            .filter(|mind| {
                mind.split_once(':')
                    .is_some_and(|(_, level)| Self::new(level).is_ok())
            })
            .map(ToString::to_string)
            .collect()
    }

    fn fly<'a>(&'a self, seat: Seat<'a>) -> Flight<'a> {
        Box::pin(async move {
            self.fly_through(seat.link, seat.deck, seat.transcript, seat.play)
                .await
                .map(|played| Piloted::Played(Box::new(played)))
        })
    }
}
