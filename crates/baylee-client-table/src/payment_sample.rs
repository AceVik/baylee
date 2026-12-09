//! A payment the player confirmed, kept as a sample for a better auto-tap
//! (`baylee_protocol::payments`, `docs/protocol.md` §"Payment samples").
//!
//! The draft knows what the player chose and struck, and the suggestion for
//! what is left; what the client suggested before the player touched it is
//! noted as the draft opens ([`Duel::pay_first`]). When the payment leaves
//! the client — a window's taps as one `PayWindow`, an armed deed's as the
//! taps of its run — the two are put side by side with what could have
//! paid, and the sample waits in [`Duel::payment_samples`] for the interface
//! around the table to send it.
//!
//! A cast paid in the window it opened (CR 601.2g) is one payment and one
//! sample: the window's, with the suggestion the player saw before the
//! cast. A cast taken back before it is paid leaves none.

#[allow(clippy::wildcard_imports)] // the crate root's own vocabulary
use super::*;

use baylee_client_core::manaplan::{self, Step, Tap};
use baylee_protocol::payments::{self, PaidFor, PaymentSample, SampleCard};

/// The most samples waiting to be sent. A table that cannot send them (no
/// gateway signed in, a gateway that does not take them) drops the oldest.
pub const MAX_WAITING: usize = 32;

/// What a sample says before its paid taps are known: read off the draft
/// while it still belongs to its payment, because an armed deed's draft
/// goes with the deed.
#[derive(Clone, Debug)]
pub struct SampleAhead {
    paying: PaidFor,
    card: Option<SampleCard>,
    cost: String,
    pool: [u8; 6],
    life: i32,
    own_turn: bool,
    sources: Vec<manaplan::Source>,
    hand: Vec<SampleCard>,
    first: Vec<Step>,
    struck: Vec<ObjectId>,
    cards: Vec<(ObjectId, Option<SampleCard>)>,
}

impl Duel {
    /// Notes the suggestion of a draft while the player has not touched it:
    /// the latest plan for this payment, so a plan worked out against a view
    /// that was not yet fresh (the two edges arrive in either order) gives
    /// way to the one the player saw. Called after every fresh plan; once the
    /// player chose or struck anything it stands, and a draft for another
    /// payment forgets it.
    pub(crate) fn note_first_suggestion(&mut self) {
        if self.pay_first.as_ref().map(|(owner, _)| *owner) != self.pay_for {
            self.pay_first = None;
        }
        if !self.pay_staged.is_edited()
            && let (Some(owner), Some(plan)) = (self.pay_for, self.owed_plan.as_ref())
        {
            self.pay_first = Some((owner, plan.steps.clone()));
        }
    }

    /// Hands a window the suggestion the player saw before the cast that
    /// opened it, when they corrected it there: theirs is the first
    /// suggestion of this payment, not the window's own.
    pub(crate) fn carry_first_suggestion(&mut self, first: &[Step]) {
        if let Some(owner @ PayFor::Window(_)) = self.pay_for {
            self.pay_first = Some((owner, first.to_vec()));
        }
    }

    /// The suggestion as the draft being made for the current payment
    /// opened; empty when none was noted.
    #[must_use]
    pub fn first_suggestion(&self) -> Vec<Step> {
        self.pay_first
            .as_ref()
            .filter(|(owner, _)| Some(*owner) == self.pay_for)
            .map(|(_, steps)| steps.clone())
            .unwrap_or_default()
    }

    /// What a sample of the payment being drafted says, short of its paid
    /// taps: `None` while nothing is drafted.
    #[must_use]
    pub fn sample_ahead(&self) -> Option<SampleAhead> {
        let owner = self.draft_owner()?;
        let view = self.view.as_ref()?;
        let (cost, window) = self.payment_inputs()?;
        let payer = baylee_client_core::decision::resource_player(view);
        let seat = view.seat(payer)?;
        let card_of = |id: ObjectId| -> Option<SampleCard> {
            let card = view
                .object(id)
                .and_then(|o| o.card)
                .or_else(|| view.hand.iter().find(|h| h.id == id).map(|h| h.card))?;
            Some(SampleCard {
                index: card.index.get(),
                face: card.face,
            })
        };
        let (paying, paid_for) = match owner {
            PayFor::Armed(object, RunEnd::Cast) => (PaidFor::Spell, Some(object)),
            PayFor::Armed(object, _) => (PaidFor::Ability, Some(object)),
            PayFor::Window(_) => match view.casting {
                Some(spell) => (PaidFor::Spell, Some(spell)),
                None => (PaidFor::Window, None),
            },
        };
        let pool = window.pool;
        let pool = [
            pool.white,
            pool.blue,
            pool.black,
            pool.red,
            pool.green,
            pool.colorless,
        ]
        .map(|n| u8::try_from(n).unwrap_or(u8::MAX));
        let hand = view
            .hand
            .iter()
            .filter(|h| Some(h.id) != paid_for)
            .take(payments::MAX_HAND)
            .map(|h| SampleCard {
                index: h.card.index.get(),
                face: h.card.face,
            })
            .collect();
        let cards = window
            .sources
            .iter()
            .map(|s| (s.id, card_of(s.id)))
            .collect();
        Some(SampleAhead {
            paying,
            card: paid_for.and_then(card_of),
            cost: cost.to_string(),
            pool,
            life: seat.life,
            own_turn: view.active == payer,
            sources: window.sources,
            hand,
            first: self.first_suggestion(),
            struck: self.pay_staged.struck().to_vec(),
            cards,
        })
    }

    /// Puts the sample of a payment that left the client with `paid` in
    /// line to be sent, when it keeps to its shape; the oldest waiting goes
    /// when the line is full.
    pub(crate) fn keep_sample(&mut self, ahead: SampleAhead, paid: &[Step]) {
        let Some(sample) = ahead.with_paid(paid) else {
            return;
        };
        if self.payment_samples.len() >= MAX_WAITING {
            self.payment_samples.remove(0);
        }
        self.payment_samples.push(sample);
    }
}

impl SampleAhead {
    /// The sample, with the taps that were paid; `None` where it would not
    /// keep to its shape (more sources than it may list, a cost in symbols
    /// the notation check does not take) or taps nothing at all.
    fn with_paid(self, paid: &[Step]) -> Option<PaymentSample> {
        let mut sources: Vec<payments::SampleSource> = self
            .sources
            .iter()
            .zip(&self.cards)
            .map(|(source, (_, card))| payments::SampleSource {
                card: *card,
                ability: ability_of(source.tap),
                colors: mask(&source.colors),
                amount: source.amount,
                priced: source.priced,
            })
            .collect();
        let mut ways: Vec<(ObjectId, Tap)> = self.sources.iter().map(|s| (s.id, s.tap)).collect();
        // A tap of a source the window did not list (a source the player
        // chose by hand whose way is not among them) is listed with it, as
        // the step says it was made.
        let mut index_of = |step: &Step| -> Option<u16> {
            let at = ways
                .iter()
                .position(|&(id, tap)| id == step.source && tap == step.tap)
                .unwrap_or_else(|| {
                    let card = self
                        .cards
                        .iter()
                        .find(|(id, _)| *id == step.source)
                        .and_then(|(_, card)| *card);
                    sources.push(payments::SampleSource {
                        card,
                        ability: ability_of(step.tap),
                        colors: step.color.map_or(0, |c| 1_u8 << c.index()),
                        amount: 1,
                        priced: false,
                    });
                    ways.push((step.source, step.tap));
                    ways.len() - 1
                });
            u16::try_from(at).ok()
        };
        let mut taps = |steps: &[Step]| -> Option<Vec<payments::SampleTap>> {
            steps
                .iter()
                .map(|step| {
                    Some(payments::SampleTap {
                        source: index_of(step)?,
                        color: step.color.and_then(|c| u8::try_from(c.index()).ok()),
                    })
                })
                .collect()
        };
        let first = taps(&self.first)?;
        let paid = taps(paid)?;
        let struck = ways
            .iter()
            .enumerate()
            .filter(|(_, (id, _))| self.struck.contains(id))
            .map(|(at, _)| u16::try_from(at).ok())
            .collect::<Option<Vec<_>>>()?;
        let sample = PaymentSample {
            format: payments::FORMAT,
            planner: manaplan::REVISION,
            paying: self.paying,
            card: self.card,
            cost: self.cost,
            pool: self.pool,
            life: self.life,
            own_turn: self.own_turn,
            sources,
            hand: self.hand,
            first,
            paid,
            struck,
        };
        sample.check().ok()?;
        Some(sample)
    }
}

/// The printed ability a tap uses, by index; `None` for a basic land type's.
fn ability_of(tap: Tap) -> Option<u32> {
    match tap {
        Tap::Intrinsic => None,
        Tap::Ability(index) => Some(index),
    }
}

/// `colors` as one bit each, `W U B R G C`.
fn mask(colors: &[baylee_core::mana::ManaColor]) -> u8 {
    colors.iter().fold(0_u8, |mask, c| mask | 1 << c.index())
}
