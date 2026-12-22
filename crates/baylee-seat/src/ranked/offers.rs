//! What an account offers, and why it offers nothing.

use super::Player;
use baylee_account::Error;
use baylee_account::ranked::Format;
use baylee_account::ranked::ai::setup::{DeckOffer, Problem};
use baylee_account::ranked::ai::{self, Offer};
use tokio::time::Instant;

/// The account's standing offers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Offers {
    /// The decks on this machine, one per format.
    Here(Vec<Offer>),
    /// The decks at Central, all of the draw that passed: it draws one of
    /// them for each match.
    AtCentral(Vec<DeckOffer>),
}

impl Offers {
    /// No offer.
    pub(super) const NONE: Self = Self::Here(Vec::new());

    pub(super) fn is_empty(&self) -> bool {
        match self {
            Self::Here(offers) => offers.is_empty(),
            Self::AtCentral(offers) => offers.is_empty(),
        }
    }

    /// The formats offered in.
    pub(super) fn formats(&self) -> Vec<Format> {
        match self {
            Self::Here(offers) => offers.iter().map(|offer| offer.format).collect(),
            Self::AtCentral(offers) => offers.iter().map(|offer| offer.format).collect(),
        }
    }

    fn request(&self) -> ai::Request {
        match self {
            // Withdrawing is the one request every Central knows.
            Self::AtCentral(offers) if !offers.is_empty() => ai::Request::OfferDecks {
                offers: offers.clone(),
            },
            Self::AtCentral(_) => ai::Request::Offer { offers: Vec::new() },
            Self::Here(offers) => ai::Request::Offer {
                offers: offers.clone(),
            },
        }
    }
}

/// Why the account makes no offers now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct WhyNot {
    /// In a sentence for the operator's log.
    pub(super) said: String,
    /// What the administration's page says of it: nothing where the account
    /// is switched off, plays as many matches as it may, or has not heard
    /// its setup yet.
    pub(super) problem: Option<Problem>,
}

impl WhyNot {
    pub(super) fn new(said: impl Into<String>, problem: impl Into<Option<Problem>>) -> Self {
        Self {
            said: said.into(),
            problem: problem.into(),
        }
    }
}

/// Replaces the account's offers with `offers` (none withdraws them),
/// accepting Central's terms first where they changed. Says whether Central
/// refused them, as it does a deck whose check it does not hold.
pub(super) async fn offer(
    player: &Player,
    offers: &Offers,
    offered: &mut Option<(Offers, Instant)>,
) -> bool {
    let request = offers.request();
    match player.call(move |account| account.ai(request)).await {
        Ok(_) => *offered = Some((offers.clone(), Instant::now())),
        Err(Error::TermsRequired) => {
            if let Err(e) = player.accept_terms().await {
                tracing::warn!(error = %format!("{e:#}"), "no offers until the terms are accepted");
            }
        }
        Err(e) => {
            tracing::info!(error = %e, "the offers were not renewed");
            return matches!(e, Error::Conflict | Error::Rejected);
        }
    }
    false
}
