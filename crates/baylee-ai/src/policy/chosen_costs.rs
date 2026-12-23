//! Additional costs answered with more than yes or no
//! (`FaceDef::chosen_costs`): how many objects to name, and how often to pay
//! a cost that may be paid any number of times (CR 601.2b).
//!
//! An object is named only where the spell needs what it takes off the cost.
//! Too few of them is the one wrong answer: a cast that cannot be paid is
//! reversed as a whole (CR 601.2h), and the seat would only begin it again.

use baylee_cards_dsl::{AbilityDef, ChosenCost, CostDeed, CostPart, FaceDef, TargetSpec, ZoneRef};
use baylee_client_core::decision::resource_player;
use baylee_client_core::manaplan;
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_core::mana::ManaCost;
use baylee_core::types::TypeSet;
use baylee_engine::choice::ChoicePrompt;
use baylee_engine::engine::DecisionContext;
use baylee_view::{ObjectStatus, PlayerView, PublicObject};

use crate::HeuristicAgent;

/// The face of the spell being announced.
fn announced_face(context: &DecisionContext<'_>) -> Option<&'static FaceDef> {
    let printed = context.printed?;
    baylee_cards::by_index(printed.card())?
        .faces
        .get(usize::from(printed.face()))
}

/// Whether tapping `object` for a cost takes nothing from the mana.
fn spare(object: &PublicObject) -> bool {
    !object.status.contains(ObjectStatus::TAPPED)
        && !object.status.is_phased_out()
        && !crate::worth::makes_mana(object)
}

/// `cost` less what the untapped creatures this seat could name for the
/// spell's chosen cost take off it ("this spell costs {1} less to cast for
/// each creature tapped this way"). One that makes mana is counted by the
/// planner as the mana it makes.
pub(crate) fn less_named(
    view: &PlayerView,
    id: ObjectId,
    face: &FaceDef,
    cost: ManaCost,
) -> ManaCost {
    let agent = HeuristicAgent::new(crate::AIProfile::default());
    face.chosen_costs
        .iter()
        .fold(cost, |cost, chosen| match chosen {
            ChosenCost::AnyNumber {
                each: CostPart::TapOther(filter),
                less,
                ..
            } if *less > 0 => {
                let named = view
                    .battlefield_of(resource_player(view))
                    .filter(|o| {
                        spare(o)
                            && agent.filter_matches(filter, view, o, ZoneRef::Battlefield, Some(id))
                                == Some(true)
                    })
                    .count();
                cost.with_less_generic(
                    u32::from(*less).saturating_mul(u32::try_from(named).unwrap_or(u32::MAX)),
                )
            }
            _ => cost,
        })
}

/// Who gains the life of the cost being paid ("you may have an opponent
/// gain 3 life"): the opponent with the most of it, to whom it means least.
/// `None` when the question is another one.
pub(crate) fn who_gains_life(
    view: &PlayerView,
    context: &DecisionContext<'_>,
    options: &[PlayerId],
) -> Option<PlayerId> {
    context.actor?;
    announced_face(context)?
        .alternative_costs
        .iter()
        .flat_map(|alternative| alternative.cost.parts)
        .any(|part| matches!(part, CostPart::Do(CostDeed::OpponentGainsLife(_))))
        .then(|| {
            options
                .iter()
                .copied()
                .max_by_key(|&player| view.seat(player).map(|seat| seat.life))
        })?
}

impl HeuristicAgent {
    /// The objects to name for a chosen cost of the spell being announced;
    /// `None` when the question is another one.
    pub(crate) fn name_for_chosen_cost(
        &self,
        view: &PlayerView,
        context: &DecisionContext<'_>,
        options: &[ObjectId],
        (min, max): (u8, u8),
        prompt: ChoicePrompt,
    ) -> Option<Vec<ObjectId>> {
        context.actor?;
        let (less, copies) = announced_face(context)?
            .chosen_costs
            .iter()
            .find_map(|cost| {
                let ChosenCost::AnyNumber { each, less, copies } = cost else {
                    return None;
                };
                let asks = match each {
                    CostPart::Sacrifice(_) => ChoicePrompt::CostSacrifice,
                    CostPart::TapOther(_) => ChoicePrompt::CostTap,
                    CostPart::ExileFromHand(_) => ChoicePrompt::CostExile,
                    _ => return None,
                };
                (asks == prompt).then_some((u32::from(*less), *copies))
            })?;
        let value = Self::card_value(view);
        let mut order = options.to_vec();
        order.sort_by_key(|id| {
            view.object(*id).map_or((false, value(id), 0), |object| {
                (
                    crate::worth::makes_mana(object),
                    i64::from(object.power.unwrap_or(0)),
                    i64::from(object.toughness.unwrap_or(0)),
                )
            })
        });
        let (min, max) = (usize::from(min), usize::from(max).min(order.len()));
        let wanted = if less > 0 {
            Self::fewest_that_pay(view, context, less, max)
        } else if copies && prompt == ChoicePrompt::CostTap {
            // One copy for each more creature it could be aimed at.
            self.enemy_creatures(view).saturating_sub(1)
        } else {
            // A creature for a card is a trade this heuristic does not make.
            0
        };
        order.truncate(wanted.clamp(min, max.max(min)));
        Some(order)
    }

    /// The fewest objects that leave a price the floating mana pays; all of
    /// them where none does.
    fn fewest_that_pay(
        view: &PlayerView,
        context: &DecisionContext<'_>,
        less: u32,
        most: usize,
    ) -> usize {
        let (Some(cost), Some(seat)) = (context.cost, view.seat(resource_player(view))) else {
            return most;
        };
        let cost = cost.with_x(0);
        (0..=most)
            .find(|&n| {
                let off = less.saturating_mul(u32::try_from(n).unwrap_or(u32::MAX));
                manaplan::plan_frozen(&cost.with_less_generic(off), &seat.mana_pool, &[]).is_some()
            })
            .unwrap_or(most)
    }

    fn enemy_creatures(&self, view: &PlayerView) -> usize {
        self.enemies(view, resource_player(view), &|o| {
            o.types.contains(TypeSet::CREATURE)
        })
    }

    fn enemies(
        &self,
        view: &PlayerView,
        me: PlayerId,
        fits: &dyn Fn(&PublicObject) -> bool,
    ) -> usize {
        view.battlefield
            .iter()
            .filter(|o| self.hostile(o.controller, me) && !o.status.is_phased_out() && fits(o))
            .count()
    }

    /// How often to pay an additional cost that may be paid any number of
    /// times (`NumberPrompt::Replicate`).
    ///
    /// A replicate cost of mana alone is bounded by the pool, and each
    /// payment is the spell once more (CR 702.56a), so all of them are taken.
    /// Another repeated cost is open while a land is left to tap: as often as
    /// the floating mana pays it, and no more targets than an opponent has.
    pub(crate) fn times_to_pay(
        &self,
        view: &PlayerView,
        context: &DecisionContext<'_>,
        each: ManaCost,
        min: u32,
        max: u32,
    ) -> u32 {
        let Some(face) = announced_face(context).filter(|face| {
            face.chosen_costs
                .iter()
                .any(|cost| matches!(cost, ChosenCost::Repeated { cost, .. } if cost.mana == each))
        }) else {
            return max;
        };
        if each == ManaCost::ZERO {
            let enemies = u32::try_from(self.enemy_creatures(view)).unwrap_or(u32::MAX);
            return enemies.saturating_sub(1).clamp(min, max);
        }
        let paid = super::multikicks(view, context, each, min, max);
        let Some(targets) = self.enemy_targets(view, context) else {
            return paid;
        };
        // What an earlier question of the same cast has already paid for.
        let earlier = context.cost.map_or(0, |cost| {
            cost.cmc().saturating_sub(face.mana_cost.cmc()) / each.cmc().max(1)
        });
        paid.min(targets.saturating_sub(1).saturating_sub(earlier))
            .clamp(min, max)
    }

    /// How many permanents of opponents the spell could aim at, where a cost
    /// counts its targets; `None` where none does.
    fn enemy_targets(&self, view: &PlayerView, context: &DecisionContext<'_>) -> Option<u32> {
        let printed = context.printed?;
        let counted = baylee_cards::by_index(printed.card())?
            .abilities_for_face(usize::from(printed.face()))
            .iter()
            .find_map(|ability| match ability {
                AbilityDef::Spell {
                    targets,
                    second_targets,
                    ..
                } => [*targets, *second_targets]
                    .into_iter()
                    .flatten()
                    .find(|req| req.counted_bounds().is_some()),
                _ => None,
            })?;
        let TargetSpec::Object(filter) = counted.spec else {
            return None;
        };
        let count = self.enemies(view, resource_player(view), &|o| {
            self.filter_matches(filter, view, o, ZoneRef::Battlefield, context.source)
                != Some(false)
        });
        Some(u32::try_from(count).unwrap_or(u32::MAX))
    }
}
