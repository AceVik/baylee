use super::{
    AbilityDef, AbilityLoc, ActivationTiming, CardLookup, Cause, Cost, CostPart, Engine,
    EngineError, GameEvent, GameObject, LegalActions, NameRef, ObjectId, Pending, Phase, PlanKind,
    PlayerId, Resolution, SmallVec, Status, TypeSet, Zone, ZoneLocation, ZonePosition, casting,
    cost_wizard, eval, resolve,
};
use crate::choice::TargetPrompt;
use baylee_cards_dsl::{ActivationLimit, ActivationZone};

mod activation;
pub(super) mod costs;
mod exile_costs;
mod from_exile;
mod grants;
mod limits;
mod loyalty;
mod loyalty_x;
mod modes;
mod offers;
pub(crate) use modes::ActivationMode;
mod payment;
pub(crate) use payment::ActivationPayment;
mod prepared;
mod restrictions;
mod stack;
mod x_value;
pub(super) use stack::etb_announced_from_source;

#[cfg(test)]
thread_local! {
    /// Set, [`Engine::release_activation_capture`] does nothing: the engine
    /// as it was before the release, for `activation_capture_tests`' twin
    /// games, which hold the release to changing nothing but the fork.
    pub(in crate::engine) static KEEP_STALE_CAPTURE: std::cell::Cell<bool> =
        const { std::cell::Cell::new(false) };
    /// Set, the activator in `activation_target_choice` is named before the
    /// special actions return and kept after a loyalty ability is pushed:
    /// the engine as it was, for `activation_choice_tests`' lockstep games,
    /// which find every hash the change moves.
    pub(in crate::engine) static KEEP_STALE_TARGET_CHOICE: std::cell::Cell<bool> =
        const { std::cell::Cell::new(false) };
}

/// A determined activation price keeps every printed and imposed cost part
/// beside its mana and source permissions. Owning the parts lets payment
/// windows and counter continuations retain the exact announced price.
#[derive(Clone, Debug)]
#[doc(hidden)]
pub struct ActivationPrice {
    pub mana: baylee_core::mana::ManaCost,
    pub parts: SmallVec<[CostPart; 4]>,
    /// Number of trailing parts imposed by continuous effects rather than
    /// printed on the ability. Only this suffix extends legacy replay hashes.
    pub imposed: usize,
    pub allowance: casting::SourceAllowance,
    /// Exact incarnation of the permanent that granted this ability, when
    /// its cost or effect names that permanent rather than its recipient.
    pub grantor: Option<baylee_core::ids::DamageSourceRef>,
    /// The kinds the ability is of, which some mana pays for alone. Read off
    /// the ability again wherever a price is determined, so no hash needs it.
    pub kinds: casting::AbilityKinds,
}
impl ActivationPrice {
    /// What the mana of this price is spent on: an ability of `source`.
    pub(super) const fn spend(&self, source: baylee_core::ids::ObjectId) -> casting::SpendFor {
        casting::SpendFor::AbilityOf(source, self.kinds)
    }

    #[cfg(any(test, feature = "test-support"))]
    pub(super) fn new(cost: &Cost, allowance: casting::SourceAllowance) -> Self {
        Self {
            mana: cost.mana,
            parts: cost.parts.iter().copied().collect(),
            imposed: 0,
            allowance,
            grantor: None,
            kinds: casting::AbilityKinds::default(),
        }
    }

    pub(super) fn imposed_parts(&self) -> &[CostPart] {
        let start = self.parts.len().saturating_sub(self.imposed);
        &self.parts[start..]
    }

    pub(super) fn with_mana(&self, mana: baylee_core::mana::ManaCost) -> Self {
        Self {
            mana,
            ..self.clone()
        }
    }
}

/// Preserve the old `Cost` followed by `SourceAllowance` encoding used by
/// counter-order continuations. An externally imposed suffix joins the hash
/// only when present, leaving every historical activation bit-identical.
impl std::hash::Hash for ActivationPrice {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        std::hash::Hash::hash(&self.mana, state);
        let printed = self.parts.len().saturating_sub(self.imposed);
        std::hash::Hash::hash(&self.parts[..printed], state);
        std::hash::Hash::hash(&self.allowance, state);
        let imposed = self.imposed_parts();
        if !imposed.is_empty() {
            std::hash::Hash::hash(imposed, state);
        }
        if let Some(grantor) = self.grantor {
            std::hash::Hash::hash(&grantor, state);
        }
    }
}

/// Total energy owed by static or dynamically assembled cost parts.
pub(super) fn energy_payment(parts: &[CostPart], x: u32) -> u32 {
    parts.iter().fold(0_u32, |sum, part| {
        sum.saturating_add(match part {
            CostPart::PayEnergy(n) => u32::from(*n),
            CostPart::PayEnergyX => x,
            _ => 0,
        })
    })
}

/// The cost parts an activation would leave unpaid, and think it had paid.
///
/// This is paid in `cast_wizard` — the pitch of Force of Will — which is a
/// path `pay_cost` is never shown, so it walks past
/// it. For a spell's alternative or additional cost that is exactly right.
/// For an **activated** ability there is no wizard, and the ability is
/// offered, pressed, and its part silently not paid — a pitch cost that
/// exiles nothing.
///
/// This used to have a twin, `choice_cost_unpayable`, which named the parts an
/// activation could not pay *at all* — a sacrifice or a discard, because
/// nothing could ask which one. `cost_wizard` asks now, so that half is gone
/// and what is left here is the opposite failure: a part that would be
/// *accepted and then skipped*. `can_afford` is no longer the other half of
/// the sentence either. It reads `ExileFromHand` for real (there has to be a
/// card to exile, or the offer is dead).
///
/// That makes this the invisible one of the two failures. A cost that cannot
/// be paid ends in an error; this is offered and then granted for free, and
/// the activation *succeeds* — no test of an action can fail on it, and the
/// only evidence is the card still sitting in a hand that should have paid
/// it. Which is why
/// the reader that matters is a pool-wide guard,
/// `offer_tests::nothing_in_the_pool_carries_an_activated_cost_the_engine_would_skip`,
/// and why nothing here refuses: the parts are correct where they are used,
/// and the guard is what keeps them from being used anywhere else.
///
/// Exhaustive on purpose, and this is the enum where that matters most: a
/// `matches!` answers a *new* cost part with `false`, which here means "pay
/// it for real" and is the safe direction — but the same shape one function
/// down in `can_afford` answered `CostPart::TapOther` with silence and lost
/// the house AI a card. A part added to this enum should have to say which
/// side of this line it is on, in one word, at compile time.
pub(crate) const fn paid_by_the_casting_wizard(part: &CostPart) -> bool {
    match part {
        CostPart::ExileFromHand(_) => true,
        CostPart::TapSelf
        | CostPart::UntapSelf
        | CostPart::ExertSelf
        | CostPart::RevealChosenPlayer
        | CostPart::SacrificeSelf
        | CostPart::SacrificeGrantor
        | CostPart::Sacrifice(_)
        | CostPart::ExilePermanent(_)
        | CostPart::SacrificeX(_)
        | CostPart::SacrificeAll(_)
        | CostPart::PayLife(_)
        | CostPart::PayCommanderColors
        | CostPart::Discard(_)
        | CostPart::DiscardRandom
        | CostPart::DiscardHand
        | CostPart::DiscardLastDrawnThisTurn
        | CostPart::PayEnergy(_)
        | CostPart::PayEnergyX
        | CostPart::PayLifeX
        | CostPart::TapN { .. }
        | CostPart::TapOther(_)
        | CostPart::TapX(_)
        | CostPart::Crew(_)
        | CostPart::Saddle(_)
        | CostPart::ReturnToHand(_)
        | CostPart::ExileFromGraveyard(_)
        | CostPart::MoveCard(_)
        | CostPart::UntapOther(_)
        | CostPart::DiscardSelf
        | CostPart::ExileSelf
        | CostPart::PutSelfOnLibraryBottom
        | CostPart::Do(_)
        | CostPart::ReturnSelfToHand
        | CostPart::RemoveCounterSelf { .. }
        | CostPart::RemoveCounterSelfX { .. }
        | CostPart::RemoveAnyCounter { .. }
        | CostPart::RemoveAnyCounterX { .. }
        | CostPart::PutCounterSelf { .. }
        | CostPart::PutCounterOnOther { .. }
        | CostPart::ExileFromSingleGraveyard { .. }
        | CostPart::ExileTopOfLibrary(_)
        | CostPart::PayAttachedManaCost
        | CostPart::ReturnUnblockedAttacker
        | CostPart::DealDamageToYou(_)
        | CostPart::DiscardX(_)
        | CostPart::ExileFromGraveyardX(_)
        | CostPart::Forage
        | CostPart::Either(_, _)
        | CostPart::CraftMaterials { .. }
        | CostPart::Behold(_)
        | CostPart::BeholdAndExile(_)
        | CostPart::RevealFromHand(_)
        | CostPart::RevealFromHandX(_)
        | CostPart::RevealSelfFromHand
        | CostPart::CollectEvidence(_)
        | CostPart::ExileForSymbols { .. }
        | CostPart::Teamwork(_)
        | CostPart::Waterbend(_)
        | CostPart::WaterbendX => false,
    }
}

/// Whether paying `part` can refuse after something of the cost was already
/// paid, which is when [`Engine::pay_cost`] keeps a checkpoint to cancel the
/// payment with (CR 734.1).
///
/// The mana is paid first and all at once or not at all, so a cost whose
/// every part answers `false` here can refuse only before it has written
/// anything: a land's `{T}: Add {G}`, which is most of what is ever paid,
/// takes no copy of the game. Exhaustive for the reason the function above
/// is: a new part says which side it is on.
const fn can_refuse_part_way(part: &CostPart) -> bool {
    match part {
        // A move of an object that may no longer be there, a counter that
        // may already be gone, an answer that may be missing.
        CostPart::PayCommanderColors
        | CostPart::SacrificeSelf
        | CostPart::SacrificeGrantor
        | CostPart::DiscardSelf
        | CostPart::ExileSelf
        | CostPart::PutSelfOnLibraryBottom
        | CostPart::Do(_)
        | CostPart::ReturnSelfToHand
        | CostPart::RemoveCounterSelf { .. }
        | CostPart::RemoveCounterSelfX { .. }
        | CostPart::RemoveAnyCounter { .. }
        | CostPart::RemoveAnyCounterX { .. }
        | CostPart::Sacrifice(_)
        | CostPart::ExilePermanent(_)
        | CostPart::SacrificeX(_)
        | CostPart::SacrificeAll(_)
        | CostPart::Discard(_)
        | CostPart::DiscardX(_)
        | CostPart::DiscardRandom
        | CostPart::DiscardHand
        | CostPart::DiscardLastDrawnThisTurn
        | CostPart::PayEnergy(_)
        | CostPart::PayEnergyX
        | CostPart::TapN { .. }
        | CostPart::TapOther(_)
        | CostPart::TapX(_)
        | CostPart::Crew(_)
        | CostPart::Saddle(_)
        | CostPart::ReturnToHand(_)
        | CostPart::ReturnUnblockedAttacker
        | CostPart::ExileFromGraveyard(_)
        | CostPart::MoveCard(_)
        | CostPart::UntapOther(_)
        | CostPart::ExileFromGraveyardX(_)
        | CostPart::ExileFromSingleGraveyard { .. }
        | CostPart::ExileTopOfLibrary(_)
        | CostPart::PutCounterOnOther { .. }
        | CostPart::Forage
        | CostPart::Either(_, _)
        | CostPart::CraftMaterials { .. }
        | CostPart::Behold(_)
        | CostPart::BeholdAndExile(_)
        | CostPart::RevealFromHand(_)
        | CostPart::RevealFromHandX(_)
        | CostPart::RevealSelfFromHand
        | CostPart::CollectEvidence(_)
        | CostPart::ExileForSymbols { .. }
        | CostPart::Teamwork(_)
        | CostPart::Waterbend(_)
        | CostPart::WaterbendX => true,
        CostPart::TapSelf
        | CostPart::UntapSelf
        | CostPart::ExertSelf
        | CostPart::RevealChosenPlayer
        | CostPart::PayLife(_)
        | CostPart::DealDamageToYou(_)
        | CostPart::PutCounterSelf { .. }
        | CostPart::ExileFromHand(_)
        | CostPart::PayLifeX
        | CostPart::PayAttachedManaCost => false,
    }
}

/// Whether an ability's effects ask how often it has been activated this
/// turn (`Effect::IfActivatedThisTurnAtLeast`, Dragon Whelp), anywhere in
/// the list: then its activations are counted as they happen.
fn asks_its_activations(effects: &'static [baylee_cards_dsl::Effect]) -> bool {
    let mut asks = false;
    baylee_cards_dsl::Effect::walk(effects, &mut 0, &mut |effect| {
        asks |= matches!(
            effect,
            baylee_cards_dsl::Effect::IfActivatedThisTurnAtLeast { .. }
        );
    });
    asks
}

impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    /// Whether the offered activation `(source, index)` is a mana ability,
    /// asked of the object's own list or, for a granted slot, of the grants
    /// — the one reading both narrowings share.
    pub(super) fn is_mana_offer(&self, source: ObjectId, index: u32) -> bool {
        let Some(obj) = self.state.object(source) else {
            return false;
        };
        if crate::choice::granted_slot(index).is_some() {
            return crate::effects::granted_activated(&self.state, source)
                .find(|grant| grant.id == index)
                .is_some_and(|granted| granted.mana_ability);
        }
        obj.abilities(&self.lookup)
            .get(index as usize)
            .is_some_and(AbilityDef::is_mana_ability)
    }

    /// Mana abilities usable during another cost's payment, without priority.
    pub(super) fn is_payment_mana_offer(&self, source: ObjectId, index: u32) -> bool {
        self.is_mana_offer(source, index)
            && !matches!(
                self.activation_definition(source, index),
                Some(
                    AbilityDef::Activated {
                        timing: ActivationTiming::PriorityOnly,
                        ..
                    } | AbilityDef::ModalActivated {
                        timing: ActivationTiming::PriorityOnly,
                        ..
                    } | AbilityDef::ActivatedConditional {
                        timing: ActivationTiming::PriorityOnly,
                        ..
                    }
                )
            )
    }

    // ---------------------------------------------------- S3: abilities
}
