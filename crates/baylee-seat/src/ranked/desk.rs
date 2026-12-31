//! What an administrator set up for the account at Central, as its runner
//! keeps it (baylee-central `central:docs/play/ai-setup.md` §11): asked
//! again every [`super::Settings::reread_setup`], its decks fetched and
//! checked ([`Rack`]), and what goes back: the checks, why the account
//! makes no offers, and the minds this runner can fly.
//!
//! A Central from before the setup refuses the question. The account then
//! plays the decks on this machine as it always did, and Central is asked
//! again in an hour.

use super::rack::{Rack, Version};
use super::{Frozen, Player};
use crate::deckbuild::facts::Facts;
use baylee_account::Error;
use baylee_account::ranked::ai::setup::{DeckList, Problem, Setup};
use baylee_account::ranked::ai::{Request, Response, league::PathReport};
use baylee_account::ranked::{Format, ai::setup};
use std::sync::Arc;
use std::time::Duration;
use tokio::time::Instant;

/// How long a Central that knows no setup is left alone.
const OLDER_ASKED_AGAIN: Duration = Duration::from_hours(1);
/// How often the minds are announced: the page says when one was last seen.
const ANNOUNCE_EVERY: Duration = Duration::from_hours(6);
/// How often Central hears how the ways to a league AI's model stand, though
/// nothing changed: the page says when it was last told.
const WAYS_EVERY: Duration = Duration::from_mins(10);

/// What Central says it holds for the account.
enum Held {
    /// Not asked yet, or never answered: nothing is offered, since decks
    /// set at Central are all the account may play.
    Unknown,
    /// This Central knows no setup.
    Older,
    /// The setup.
    Setup(Box<Setup>),
}

/// What Central was last told of why the account makes no offers.
#[derive(PartialEq, Eq)]
enum Told {
    Nothing,
    /// The reason, or that it makes some.
    Said(Option<Problem>),
}

/// The account's setup and its decks.
pub(super) struct Desk {
    local_ids: std::collections::BTreeMap<Format, uuid::Uuid>,
    published: Option<Vec<baylee_account::book::DeckCover>>,
    attempted: Option<Instant>,
    held: Held,
    asked: Option<Instant>,
    pub(super) rack: Rack,
    told: Told,
    announced: Option<Instant>,
    ways: Option<(Vec<PathReport>, Instant)>,
}

/// Where the account's decks are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DecksAt {
    /// Not known yet.
    Unknown,
    /// On this machine.
    Here,
    /// At Central.
    Central,
}

impl Desk {
    pub(super) fn new() -> Self {
        Self {
            local_ids: std::collections::BTreeMap::new(),
            published: None,
            attempted: None,
            held: Held::Unknown,
            asked: None,
            rack: Rack::default(),
            told: Told::Nothing,
            announced: None,
            ways: None,
        }
    }

    /// Where the account's decks are, as last heard.
    pub(super) fn decks_at(&self) -> DecksAt {
        match &self.held {
            Held::Unknown => DecksAt::Unknown,
            Held::Setup(setup) if setup.decks_here => DecksAt::Central,
            Held::Older | Held::Setup(_) => DecksAt::Here,
        }
    }

    /// The setup, if this Central has one for the account.
    pub(super) fn setup(&self) -> Option<&Setup> {
        match &self.held {
            Held::Setup(setup) => Some(setup),
            Held::Unknown | Held::Older => None,
        }
    }

    /// The prompt for the account's language model.
    pub(super) fn guidance(&self) -> Option<Arc<str>> {
        self.setup()?.guidance.as_deref().map(Arc::from)
    }

    /// The session is a new one: a Central that knew no setup may know one.
    pub(super) fn ask_again(&mut self) {
        self.published = None;
        self.attempted = None;
        self.asked = None;
    }

    /// Asks for the setup when it is time, fetches the versions it does not
    /// hold, holds them to `facts` and reports what the check says.
    pub(super) async fn refresh(
        &mut self,
        player: &Player,
        facts: Option<&Facts>,
        every: Duration,
    ) {
        let wait = match self.held {
            Held::Unknown => Duration::ZERO,
            Held::Older => OLDER_ASKED_AGAIN,
            Held::Setup(_) => every,
        };
        if self.asked.is_some_and(|at| at.elapsed() < wait) {
            return;
        }
        match player.call(|account| account.ai(Request::Setup)).await {
            Ok(Response::Setup { setup }) => {
                self.asked = Some(Instant::now());
                self.take(setup);
            }
            Err(Error::Rejected) => {
                self.asked = Some(Instant::now());
                if !matches!(self.held, Held::Older) {
                    tracing::info!(
                        "this Central holds no setup for AI players; playing the decks on this machine"
                    );
                }
                self.held = Held::Older;
                return;
            }
            Ok(_) => {
                tracing::warn!("Central answered the setup with something else");
                return;
            }
            Err(e) => {
                tracing::info!(error = %e, "Central could not say the setup");
                return;
            }
        }
        if self.decks_at() == DecksAt::Central {
            self.fetch(player).await;
            if let Some(facts) = facts {
                self.report_checks(player, facts).await;
            }
        }
    }

    pub(super) async fn publish(&mut self, player: &Player, shelf: &super::Shelf) {
        use baylee_account::{book::MAX_COVERS, covers};
        if !covers::PROFILE_COVERS_LIVE
            || self
                .attempted
                .is_some_and(|at| at.elapsed() < Duration::from_secs(30))
        {
            return;
        }
        let offered: Vec<_> = match self.decks_at() {
            DecksAt::Unknown => return,
            DecksAt::Central if !self.rack.wanted().is_empty() => return,
            DecksAt::Central => self
                .rack
                .offers()
                .into_iter()
                .flat_map(|o| o.decks)
                .filter_map(|key| self.rack.by_digest(&key))
                .map(|((id, _), deck)| (uuid::Uuid::from_bytes(id), deck))
                .collect(),
            // Local shelves have one slot per format and no Central key.
            DecksAt::Here => shelf
                .offers()
                .into_iter()
                .filter_map(|offer| {
                    let id = self
                        .local_ids
                        .entry(offer.format)
                        .or_insert_with(uuid::Uuid::now_v7);
                    Some((*id, shelf.by_digest(&offer.deck)?))
                })
                .collect(),
        };
        let next: Vec<_> = offered
            .into_iter()
            .filter_map(|(id, frozen)| {
                let d = &frozen.deck;
                let portrait = baylee_cards::digest::digest(&d.cards, &d.sideboard, &d.commanders);
                covers::entry(
                    id,
                    &frozen.bridge.name,
                    d.format.as_str(),
                    &portrait,
                    Some(frozen.digest),
                )
            })
            .take(MAX_COVERS)
            .collect();
        if self.published.as_ref() == Some(&next) {
            return;
        }
        self.attempted = Some(Instant::now());
        let send = next.clone();
        if player
            .call(move |a| a.publish_covers(&[], &send))
            .await
            .is_ok()
        {
            self.published = Some(next);
        }
    }

    fn take(&mut self, setup: Setup) {
        let new = self
            .setup()
            .is_none_or(|before| before.revision != setup.revision);
        if new {
            tracing::info!(
                revision = setup.revision,
                decks_at_central = setup.decks_here,
                decks = setup.decks.len(),
                prompt = setup.guidance.is_some(),
                own_changes = setup.changes.is_some(),
                "the setup at Central"
            );
        }
        self.rack.draws(setup.decks.clone());
        self.held = Held::Setup(Box::new(setup));
    }

    async fn fetch(&mut self, player: &Player) {
        for (deck, version) in self.rack.wanted() {
            match player
                .call(move |account| account.ai(Request::Deck { deck, version }))
                .await
            {
                Ok(Response::Deck { list: Some(list) }) => self.rack.keep(list),
                // Changed since: the next setup names the version in force.
                Ok(_) => self.asked = None,
                Err(e) => tracing::info!(error = %e, "a deck at Central could not be fetched"),
            }
        }
    }

    async fn report_checks(&mut self, player: &Player, facts: &Facts) {
        let checks = self.rack.check(facts);
        for batch in checks.chunks(setup::MAX_DECKS) {
            for check in batch {
                if let setup::Verdict::Refused { problems } = &check.verdict {
                    let name = self
                        .rack
                        .list((check.deck, check.version))
                        .map_or("", |list| list.deck.name.as_str());
                    tracing::warn!(
                        deck = name,
                        version = check.version,
                        problems = %problems.join("; "),
                        "a deck at Central that a host would refuse"
                    );
                }
            }
            let sent = batch.to_vec();
            match player
                .call(move |account| account.ai(Request::Checked { checks: sent }))
                .await
            {
                Ok(_) => self.rack.told(batch.to_vec()),
                Err(e) => {
                    // Told again with the next setup.
                    tracing::info!(error = %e, "the decks' checks were not reported");
                    return;
                }
            }
        }
    }

    /// The deck of a match made with a version no longer held, asked of
    /// Central: a runner that restarted while the match runs.
    ///
    /// # Errors
    /// Central did not answer: the match may still be played, so it is asked
    /// again.
    pub(super) async fn recall(
        &mut self,
        player: &Player,
        format: Format,
        digest: [u8; 32],
    ) -> Result<Option<Arc<Frozen>>, Error> {
        match self.held {
            Held::Unknown => return Err(Error::Unavailable),
            Held::Older => return Ok(None),
            Held::Setup(_) => {}
        }
        let answer = player
            .call(move |account| {
                account.ai(Request::Recall {
                    format,
                    commitment: digest,
                })
            })
            .await;
        match answer {
            Ok(Response::Deck { list: Some(list) }) => Ok(self.rack.recalled(list, &digest)),
            Ok(_) | Err(Error::Rejected) => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// Tells Central why the account makes no offers, or that it does, when
    /// that changed.
    pub(super) async fn report(&mut self, player: &Player, problem: Option<Problem>) {
        if self.setup().is_none() || self.told == Told::Said(problem) {
            return;
        }
        if let Ok(Response::Noted) = player
            .call(move |account| account.ai(Request::Report { problem }))
            .await
        {
            self.told = Told::Said(problem);
        }
    }

    /// Announces the minds this runner can fly, for the administrator's
    /// choice, now and every six hours.
    pub(super) async fn announce(&mut self, player: &Player, minds: Vec<String>) {
        if self.setup().is_none()
            || self
                .announced
                .is_some_and(|at| at.elapsed() < ANNOUNCE_EVERY)
        {
            return;
        }
        // One that is refused is not tried again before its time either.
        self.announced = Some(Instant::now());
        if let Err(e) = player
            .call(move |account| account.ai(Request::Announce { minds }))
            .await
        {
            tracing::info!(error = %e, "the runner's minds were not announced");
        }
    }

    /// Tells Central how the ways to the account's own model stand, when that
    /// changed and every ten minutes.
    pub(super) async fn ways(&mut self, player: &Player, ways: Vec<PathReport>) {
        if ways.is_empty()
            || self.setup().is_none_or(|setup| setup.seat.is_none())
            || self
                .ways
                .as_ref()
                .is_some_and(|(told, at)| *told == ways && at.elapsed() < WAYS_EVERY)
        {
            return;
        }
        let sent = ways.clone();
        match player
            .call(move |account| account.ai(Request::Paths { paths: sent }))
            .await
        {
            Ok(_) => self.ways = Some((ways, Instant::now())),
            Err(e) => tracing::info!(error = %e, "the ways to the model were not told"),
        }
    }

    /// The version a deck was offered as, and the cards of it.
    pub(super) fn version_of(&self, digest: &[u8; 32]) -> Option<(Version, &DeckList)> {
        let (version, _) = self.rack.by_digest(digest)?;
        Some((version, self.rack.list(version)?))
    }
}

/// Where the games a deck at Central played are written down, beneath the
/// account's deck directory.
pub(super) fn chronicle_of(
    decks: &std::path::Path,
    deck: baylee_account::ranked::Id,
) -> std::path::PathBuf {
    decks
        .join("central")
        .join(uuid::Uuid::from_bytes(deck).to_string())
}
