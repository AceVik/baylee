//! A payment window's taps, staged on this side of the wire until the player
//! confirms them (`PlayerAction::PayWindow`, `docs/protocol.md` §"Paying a
//! window in one action").
//!
//! A CR 605.3a window — a spell's own cost, an activation's, a tax, a pact,
//! ward — used to be paid one mana ability per round trip, and every tap was
//! real the moment it was clicked: a painland dealt its damage, a City of
//! Brass its point, and a land tapped by mistake stayed tapped. The engine
//! now takes the whole payment as one all-or-nothing action, so the taps
//! wait here. A staged tap is a promise the player can take back until Go;
//! nothing about it reaches the engine before then.
//!
//! What this module decides, and nothing else: what the staged taps are worth
//! (an estimate by the planner's own reading of each source, never more than
//! the engine will make), what is still owed with them counted, what the
//! "Pay now" plan adds to them, and the actions they become on the wire. The
//! engine stays the judge — a payment it refuses comes back as one sentence
//! with the window still open and the staging untouched.

use baylee_core::ids::{GrantedActionId, ObjectId};
use baylee_core::mana::{ManaColor, ManaCost, ManaSymbol};
use baylee_engine::choice::{
    GrantedActionKind, GrantedActionOffer, LegalActions, PaymentStep, PlayerAction,
};
use baylee_view::ManaPoolView;

use crate::manaplan::{self, Plan, Source, Step, Tap};

/// The mana a payment window may be paid with, as `baylee_ai::spend` reads
/// it for the window (`Spend::Owed`): the unrestricted pool, every source
/// (each restricted tap the engine names for the window among them), and the
/// restricted mana the engine names for it, earmarked for the window
/// ([`manaplan::Earmarked`]): it pays what is owed and never a paid mana
/// ability's cost on the way.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WindowMana {
    /// What floats, its restricted mana left out.
    pub pool: ManaPoolView,
    /// What could be tapped.
    pub sources: Vec<Source>,
    /// The restricted mana floating that may pay the window, by colour
    /// (`ManaColor::index`).
    pub floating: [u32; 6],
    /// The restricted taps among `sources`, by permanent and action.
    pub taps: Vec<(ObjectId, Tap)>,
}

impl WindowMana {
    /// Its restricted mana, as the planner takes it.
    #[must_use]
    pub fn earmarked(&self) -> manaplan::Earmarked<'_> {
        manaplan::Earmarked {
            floating: self.floating,
            taps: &self.taps,
        }
    }
}

/// The taps staged in one payment window, in the order they were staged.
///
/// The order is the order they are sent in: a painland's damage and a mana
/// ability's trigger happen in it, so it is the player's and never sorted.
/// One step per permanent — a permanent taps once, and staging it again
/// takes it back — but for a plan's repeated activations of one permanent
/// ([`Self::extend`]: a mana ability paid by its own counters).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Staging {
    steps: Vec<Step>,
    /// Granted mana actions staged beside the taps (`TakeGrantedAction`,
    /// a fixed `AddMana` paid with life), in staging order; sent after the
    /// taps. See [`Self::toggle_granted`].
    granted: Vec<GrantedMana>,
}

/// One granted special action that adds a fixed amount of mana, staged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GrantedMana {
    /// The offer's identity.
    pub id: GrantedActionId,
    /// The mana it adds.
    pub color: ManaColor,
    /// How much of it.
    pub amount: u16,
}

impl GrantedMana {
    /// The offer as something a payment can stage: a fixed `AddMana` whose
    /// cost is not mana. A mana-costed one would spend the pool the payment
    /// is counting, so it is taken as it always was.
    #[must_use]
    pub fn of(offer: &GrantedActionOffer) -> Option<Self> {
        let GrantedActionKind::AddMana { color, amount } = offer.effect else {
            return None;
        };
        matches!(offer.cost, baylee_cards_dsl::SpecialActionCost::Life(_)).then_some(Self {
            id: offer.id,
            color,
            amount,
        })
    }
}

impl Staging {
    /// The staged taps, in staging order.
    #[must_use]
    pub fn steps(&self) -> &[Step] {
        &self.steps
    }

    /// The staged granted mana actions, in staging order.
    #[must_use]
    pub fn granted(&self) -> &[GrantedMana] {
        &self.granted
    }

    /// Whether nothing is staged.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty() && self.granted.is_empty()
    }

    /// Stages a granted mana action, or takes it back when it is staged
    /// already. Returns whether it is staged afterwards.
    pub fn toggle_granted(&mut self, granted: GrantedMana) -> bool {
        if let Some(at) = self.granted.iter().position(|g| g.id == granted.id) {
            self.granted.remove(at);
            false
        } else {
            self.granted.push(granted);
            true
        }
    }

    /// Whether `source` is staged.
    #[must_use]
    pub fn holds(&self, source: ObjectId) -> bool {
        self.steps.iter().any(|s| s.source == source)
    }

    /// Stages `step`, or — when its permanent is already staged — takes that
    /// tap back. Returns whether the step is staged afterwards.
    ///
    /// A second click on a staged permanent is always an un-stage, whatever
    /// mode it asks for: a permanent taps once, and the player who wants the
    /// other colour takes the first back and stages again.
    pub fn toggle(&mut self, step: Step) -> bool {
        if let Some(at) = self.steps.iter().position(|s| s.source == step.source) {
            self.steps.remove(at);
            false
        } else {
            self.steps.push(step);
            true
        }
    }

    /// Takes back the tap of `source`, if it is staged. Returns whether it was.
    pub fn unstage(&mut self, source: ObjectId) -> bool {
        let before = self.steps.len();
        self.steps.retain(|s| s.source != source);
        self.steps.len() != before
    }

    /// Takes every tap back.
    pub fn clear(&mut self) {
        self.steps.clear();
        self.granted.clear();
    }

    /// Appends a plan's taps behind what is staged, skipping any permanent
    /// staged before (the plan was made without them, so none should be).
    /// A permanent the plan itself uses twice is staged twice: a mana
    /// ability paid by its own counters is activated once per counter
    /// (Druids' Repository, `baylee_ai::spend::repeat_counter_sources`).
    pub fn extend(&mut self, plan: &Plan) {
        let staged = self.steps.len();
        for step in &plan.steps {
            if !self.steps[..staged].iter().any(|s| s.source == step.source) {
                self.steps.push(*step);
            }
        }
    }

    /// Drops every staged tap the engine no longer offers, and says whether
    /// any went. A permanent that left, or was tapped by something else, is
    /// not a tap this payment can still make.
    pub fn keep_offered(&mut self, legal: &LegalActions) -> bool {
        let before = self.steps.len() + self.granted.len();
        self.steps
            .retain(|step| staged_action(step, legal).is_some());
        self.granted
            .retain(|g| legal.granted_actions.iter().any(|offer| offer.id == g.id));
        self.steps.len() + self.granted.len() != before
    }

    /// The pool as it would stand with every staged tap made: `pool` plus
    /// what each step is worth by [`worth`], less what a paid mana ability
    /// spends. One whose cost does not float yet adds nothing.
    #[must_use]
    pub fn pool_with(&self, pool: &ManaPoolView, sources: &[Source]) -> ManaPoolView {
        let mut out = *pool;
        for step in &self.steps {
            if let Some(after) = manaplan::after_step(&out, step, sources) {
                out = after;
            }
        }
        for granted in &self.granted {
            *manaplan::slot(&mut out, granted.color) =
                manaplan::slot(&mut out, granted.color).saturating_add(u32::from(granted.amount));
        }
        out
    }

    /// What `cost` still asks for once the pool and the staged taps have
    /// paid what they can, in [`manaplan::remainder`]'s shape: empty once it
    /// is covered.
    #[must_use]
    pub fn remaining(
        &self,
        cost: &ManaCost,
        pool: &ManaPoolView,
        sources: &[Source],
    ) -> Vec<ManaSymbol> {
        manaplan::remainder(cost, &self.pool_with(pool, sources))
    }

    /// Whether the pool and the staged taps together pay `cost`, by the
    /// planner's own matching — the condition under which Go is the answer
    /// rather than "Pay now".
    #[must_use]
    pub fn covers(&self, cost: &ManaCost, pool: &ManaPoolView, sources: &[Source]) -> bool {
        manaplan::plan(cost, &self.pool_with(pool, sources), &[]).is_some()
    }

    /// The taps "Pay now" would add: a plan for what the pool and the staged
    /// taps leave owing, over the sources not staged yet. `None` when nothing
    /// here pays the rest; an empty plan when nothing is left to tap.
    #[must_use]
    pub fn suggest(
        &self,
        cost: &ManaCost,
        pool: &ManaPoolView,
        sources: &[Source],
    ) -> Option<Plan> {
        let free: Vec<Source> = sources
            .iter()
            .filter(|s| !self.holds(s.id))
            .cloned()
            .collect();
        manaplan::plan(cost, &self.pool_with(pool, sources), &free)
    }

    /// The pool with every staged tap made and `window`'s earmarked mana
    /// floating beside it: what pays `cost` once the staging is sent.
    fn pool_in(&self, window: &WindowMana) -> ManaPoolView {
        manaplan::with_floating(
            &self.pool_with(&window.pool, &window.sources),
            &window.floating,
        )
    }

    /// [`Self::remaining`] for a window's mana ([`WindowMana`]).
    #[must_use]
    pub fn remaining_in(&self, cost: &ManaCost, window: &WindowMana) -> Vec<ManaSymbol> {
        manaplan::remainder(cost, &self.pool_in(window))
    }

    /// [`Self::covers`] for a window's mana ([`WindowMana`]).
    #[must_use]
    pub fn covers_in(&self, cost: &ManaCost, window: &WindowMana) -> bool {
        manaplan::plan(cost, &self.pool_in(window), &[]).is_some()
    }

    /// How many staged taps the payment does not need: taken back one at a
    /// time from the latest staged, as long as what is left still covers
    /// `cost`. Zero when the staging does not cover it. The taps are the
    /// player's and are sent as staged; this is only what the confirm says,
    /// so a third land clicked for a `{2}` is not tapped unseen (QA
    /// 06.12.2026, #8).
    #[must_use]
    pub fn spare_in(&self, cost: &ManaCost, window: &WindowMana) -> usize {
        if !self.covers_in(cost, window) {
            return 0;
        }
        let mut trial = self.clone();
        let mut spare = 0;
        for at in (0..trial.steps.len()).rev() {
            let step = trial.steps.remove(at);
            if trial.covers_in(cost, window) {
                spare += 1;
            } else {
                trial.steps.insert(at, step);
            }
        }
        spare
    }

    /// [`Self::suggest`] for a window's mana ([`WindowMana`]): its restricted
    /// mana earmarked for what is owed (`manaplan::plan_earmarked`), so a
    /// paid mana ability is planned beside it and never paid with it.
    #[must_use]
    pub fn suggest_in(&self, cost: &ManaCost, window: &WindowMana) -> Option<Plan> {
        let free: Vec<Source> = window
            .sources
            .iter()
            .filter(|s| !self.holds(s.id))
            .cloned()
            .collect();
        manaplan::plan_earmarked(
            cost,
            &self.pool_with(&window.pool, &window.sources),
            window.earmarked(),
            &free,
        )
    }

    /// The `PlayerAction::PayWindow` steps: each tap as the engine offers it,
    /// followed by its colour where the tap asks one ([`Step::color`] is
    /// `Some` exactly then — an answer to a question nobody posed refuses the
    /// whole payment), then each staged granted action as
    /// `TakeGrantedAction`. `None` when anything staged is no longer offered.
    #[must_use]
    pub fn wire(&self, legal: &LegalActions) -> Option<Vec<PaymentStep>> {
        let mut out = Vec::with_capacity(self.steps.len() * 2);
        for step in &self.steps {
            out.push(staged_action(step, legal)?);
            out.extend(
                [step.color, step.second]
                    .into_iter()
                    .flatten()
                    .map(PaymentStep::ChooseColor),
            );
        }
        for granted in &self.granted {
            if !legal
                .granted_actions
                .iter()
                .any(|offer| offer.id == granted.id)
            {
                return None;
            }
            out.push(PaymentStep::TakeGrantedAction { id: granted.id });
        }
        Some(out)
    }
}

/// The action for one tap, or `None` when the engine is not offering it.
#[must_use]
pub fn tap_action(step: &Step, legal: &LegalActions) -> Option<PlayerAction> {
    tap_step(step, legal).map(PlayerAction::from)
}

/// [`tap_action`] as a step of a payment.
fn tap_step(step: &Step, legal: &LegalActions) -> Option<PaymentStep> {
    match step.tap {
        Tap::Intrinsic => legal.mana_abilities.contains(&step.source).then_some(
            PaymentStep::ActivateManaAbility {
                source: step.source,
            },
        ),
        Tap::Ability(ability_index) => legal
            .abilities
            .contains(&(step.source, ability_index))
            .then_some(PaymentStep::ActivateAbility {
                source: step.source,
                ability_index,
            }),
    }
}

/// The action for one staged tap: [`tap_action`], or a paid mana ability the
/// engine lists as a hint because its mana is not floating yet
/// (`LegalActions::unpaid_abilities`). The taps before it in the payment make
/// that mana, and the engine stays the judge of the whole.
fn staged_action(step: &Step, legal: &LegalActions) -> Option<PaymentStep> {
    tap_step(step, legal).or_else(|| {
        let Tap::Ability(ability_index) = step.tap else {
            return None;
        };
        legal
            .unpaid_abilities
            .iter()
            .any(|&(source, index, _)| source == step.source && index == ability_index)
            .then_some(PaymentStep::ActivateAbility {
                source: step.source,
                ability_index,
            })
    })
}

/// What one staged tap makes, by the planner's reading of its source: the
/// colours and counts it adds to the pool.
///
/// An estimate that never over-counts. A tap whose source this client cannot
/// read (none in `sources`, or a mode the source does not list) is worth
/// nothing here, so the remainder over-states the debt rather than hiding
/// one; the engine still counts what the tap really makes when Go is sent.
#[must_use]
pub fn worth(step: &Step, sources: &[Source]) -> Vec<(ManaColor, u32)> {
    manaplan::made_by(step, sources)
}

#[cfg(test)]
mod tests;
