//! What this gateway offers Baylee Central, by role, in one place. Today that
//! is one role: hosting ranked matches. A later role (a zone of the shared
//! world) is one more function beside [`ranked`] and one more line in
//! [`advertise`], never a second path to Central.
//!
//! An offer that is not made has a reason ([`Not`]), which the operator reads
//! in the table of parts (`parts.rs`).

use crate::engine::execution::NoRanked;
use crate::{Shared, StatusCode};
use central_api::ranked::{HostRequest, replica};
use std::sync::LazyLock;
use std::time::Duration;
use tokio::time::{MissedTickBehavior, interval, timeout};

/// `BAYLEE_RANKED_HOST=off`: this gateway hosts no ranked match. Its players
/// play ranked all the same, on other hosts.
static HOSTS_RANKED: LazyLock<bool> = LazyLock::new(|| {
    !baylee_companions::parts::off(std::env::var("BAYLEE_RANKED_HOST").ok().as_deref())
});

/// How often Central hears what this gateway offers. It believes an offer for
/// 90 seconds.
const EVERY: Duration = Duration::from_secs(20);

/// The most ranked matches one gateway offers room for.
const MOST: usize = 64;

/// Room for ranked matches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Ranked {
    /// The matches here and how many more could start.
    pub(crate) capacity: u8,
    /// Which engine it is: two hosts with the same one can play a match
    /// together. `None` for a build nobody else can have (changed source).
    pub(crate) engine: Option<replica::Digest>,
}

/// Why this gateway offers no new ranked match.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Not {
    /// `BAYLEE_RANKED_HOST=off`.
    SwitchedOff,
    /// Not linked to Baylee Central.
    Unlinked,
    /// Linked under an address nobody outside can reach.
    NoAddress(String),
    /// A deploy holds admission.
    Held,
    /// A maintenance is under way or about to begin.
    Maintenance,
    /// It lets no Baylee account in, or not everybody.
    Door {
        /// Whether Baylee accounts come in at all.
        central: bool,
        /// Whether everybody with one does.
        open: bool,
    },
    /// The card table has no verdict on every ranked format.
    CardTable,
    /// The engine: there is none another host could have.
    Engine(NoRanked),
    /// No agent has the engine.
    NoAgent,
    /// A newer release waits for games that a restart would end.
    Update,
}

impl Not {
    /// One sentence with the remedy, for the operator.
    pub(crate) fn say(&self) -> String {
        match self {
            Self::SwitchedOff => "switched off with BAYLEE_RANKED_HOST=off".into(),
            Self::Unlinked => "link this gateway to Baylee Central first".into(),
            Self::NoAddress(address) => format!(
                "it is registered at {address}, which nobody outside your network reaches: \
                 register a public HTTPS address"
            ),
            Self::Held => "no new game starts while a deploy is under way".into(),
            Self::Maintenance => {
                "no new game starts during the maintenance an administrator ordered".into()
            }
            Self::Door { central: false, .. } => {
                "players with a Baylee account cannot come in yet".into()
            }
            Self::Door { .. } => "not everybody with a Baylee account may come in".into(),
            Self::CardTable => "it waits for the card table".into(),
            Self::Engine(NoRanked::NoRelease) => format!(
                "it waits for the signed package of release {}",
                env!("CARGO_PKG_VERSION")
            ),
            Self::Engine(NoRanked::OtherSource) => format!(
                "this gateway was built from other source than the release: build the tag v{}, \
                 then ranked follows",
                env!("CARGO_PKG_VERSION")
            ),
            Self::NoAgent => "no agent with the engine is connected".into(),
            Self::Update => {
                "a newer release is installed first, as soon as the games it would end are over"
                    .into()
            }
        }
    }
}

impl Not {
    /// The settings that would let it, a line each, where one answer is right
    /// for everybody.
    pub(crate) fn set(&self) -> Option<String> {
        let Self::Door { central, open } = self else {
            return None;
        };
        let lines = [
            (!central).then_some("BAYLEE_AUTH_MODE=mixed"),
            (!open).then_some("BAYLEE_REGISTRATION=open"),
        ];
        let lines: Vec<&str> = lines.into_iter().flatten().collect();
        (!lines.is_empty()).then(|| lines.join("\n"))
    }
}

/// What this gateway offers for ranked matches now, or why nothing.
pub(crate) async fn ranked(state: &Shared) -> Result<Ranked, Not> {
    if !*HOSTS_RANKED {
        return Err(Not::SwitchedOff);
    }
    let bridge = state.central.get().ok_or(Not::Unlinked)?;
    if let Some(address) = bridge.address_nobody_reaches() {
        return Err(Not::NoAddress(address));
    }
    if state.admission.held() {
        return Err(Not::Held);
    }
    if state.maintenance.no_match() {
        return Err(Not::Maintenance);
    }
    let central = state.auth_mode().central();
    let open = state.registration == crate::registration::Registration::Open;
    if !(central && open) {
        return Err(Not::Door { central, open });
    }
    if !timeout(Duration::from_secs(4), state.pool_table())
        .await
        .ok()
        .flatten()
        .is_some_and(|facts| judges_every_ranked_deck(&facts))
    {
        return Err(Not::CardTable);
    }
    if crate::keep::blocks_an_update(state) {
        return Err(Not::Update);
    }
    let active = state
        .lobby
        .lock()
        .running()
        .filter(|g| g.ranked.is_some())
        .count();
    let agents = state.agents.lock();
    let identity = agents.ranked_identity().map_err(Not::Engine)?;
    let free = agents.installed_spare(&identity).ok_or(Not::NoAgent)?;
    Ok(Ranked {
        capacity: u8::try_from((active + free).min(MOST)).unwrap_or(64),
        engine: identity.ranked_compatibility(),
    })
}

/// Whether the card table has a verdict on every ranked format. A gateway
/// whose table is empty, or still filling, is no host: it could check no deck.
/// Highlander is judged by Vintage's column and the council's list.
fn judges_every_ranked_deck(facts: &baylee_cardtext::PoolFacts) -> bool {
    ["standard", "vintage", "commander"]
        .iter()
        .all(|key| facts.formats().iter().any(|available| available == key))
}

/// Tells Central what this gateway offers, for as long as it is linked and
/// allowed to. Returns when it is not: the ranked games here end with that.
pub(crate) async fn advertise(state: &Shared) {
    let mut beat = interval(EVERY);
    beat.set_missed_tick_behavior(MissedTickBehavior::Skip);
    loop {
        beat.tick().await;
        let Some(bridge) = state.central.get() else {
            return;
        };
        let offer = ranked(state).await;
        // The engine is named with an offer of nothing too, and before the
        // agent is back after a restart: matches here go on, and another name,
        // or none, is what a host says that lost them.
        let engine = match &offer {
            Ok(offer) => offer.engine,
            Err(_) => crate::engine::execution::own_ranked().ranked_compatibility(),
        };
        let capacity = offer.map_or(0, |offer| offer.capacity);
        let ready = if let Some(compatibility) = engine {
            let request = replica::HostRequest::Ready {
                capacity,
                compatibility,
            };
            crate::ranked::replicate::rpc(&bridge, request)
                .await
                .map(|_| ())
        } else {
            bridge
                .ranked(HostRequest::Ready { capacity })
                .await
                .map(|_| ())
        };
        // A lost connection can recover; explicit revocation stops rated games.
        if matches!(ready, Err(StatusCode::FORBIDDEN | StatusCode::UNAUTHORIZED)) {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_cardtext::{CardLine, PoolFacts, PoolFactsBody};

    #[test]
    fn a_shut_door_names_the_settings_that_open_it_and_no_other_reason_does() {
        let door = |central, open| Not::Door { central, open };
        let mixed = "BAYLEE_AUTH_MODE=mixed";
        assert_eq!(door(false, true).set().as_deref(), Some(mixed));
        let open = "BAYLEE_REGISTRATION=open";
        assert_eq!(door(true, false).set().as_deref(), Some(open));
        let both = door(false, false).set().expect("both");
        assert_eq!(both.lines().collect::<Vec<_>>(), [mixed, open]);
        assert_ne!(door(false, true).say(), door(true, false).say());
        assert_eq!(Not::Unlinked.set(), None);
    }

    #[test]
    fn a_gateway_without_a_whole_card_table_offers_no_ranked_game() {
        let table = |keys: &[&str]| {
            let card = CardLine {
                index: 1,
                legalities: keys
                    .iter()
                    .map(|key| ((*key).to_owned(), "legal".to_owned()))
                    .collect(),
                printed: Vec::new(),
            };
            PoolFacts::from(PoolFactsBody::assemble(Vec::new(), vec![card]))
        };
        assert!(!judges_every_ranked_deck(&PoolFacts::default()));
        // The council's list alone, and an import that is not finished.
        assert!(!judges_every_ranked_deck(&table(&["highlander"])));
        assert!(!judges_every_ranked_deck(&table(&[])));
        assert!(judges_every_ranked_deck(&table(&[
            "commander",
            "standard",
            "vintage"
        ])));
    }
}
