//! The prices a card can be reached at beside its printed one.
//!
//! A cast the seat taps for is cast off the pool, and the mode question
//! counts the pool (`cast_options`), so tapping for the printed cost took
//! every dearer way off the table before the question was asked: Journey of
//! Discovery with fourteen lands up was tapped for its `{2}{G}`, and at the
//! mode question the entwined `{4}{G}{G}` was gone.
//!
//! So each price the lands can pay is an option of its own, tapped for
//! before the cast, and the question then asks what it always asks, with
//! that way on it. Where each comes from depends on how the engine asks it:
//!
//! - **On the mode question**: entwine, overload and a mode with its own
//!   price, a kicker with its own targets, an alternative cost with mana in
//!   it, dash, mutate, a prototype, a back face. The engine lists these,
//!   legal targets asked and whole prices named (`LegalActions::cast_ways`),
//!   so no way is invented here.
//! - **After the cast begins**: a kicker (`YesNoPrompt::Kicker`), buyback
//!   (`YesNoPrompt::Buyback`), multikicker (`NumberPrompt::Multikicker`) and replicate
//!   (`NumberPrompt::Replicate`). Their legality is the plain cast's, so the
//!   card's own cost is read. A kicker could also be paid in the window the
//!   "yes" opens, but replicate is bounded by the pool and is asked only
//!   when the pool already pays one more.

use baylee_client_core::manaplan::Plan;
use baylee_core::ids::ObjectId;
use baylee_core::mana::ManaCost;
use baylee_engine::choice::{CastModeKind, LegalActions};
use baylee_view::{CardIdentity, PlayerView};

use super::{Reach, ReachFrom};

/// How a [`Reach`] is cast when it is not the printed cost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// A way the mode question lists.
    Mode(CastModeKind),
    /// With its kicker, which is asked after the cast begins.
    Kicker,
    /// With a specific subset of a multi-kicker face's `additional_costs`
    /// (bit `i` = `additional_costs[i]`).
    KickerMask(u8),
    /// With its buyback cost's mana paid, which is asked after the cast
    /// begins. A buyback with no mana in it has no price of its own: the
    /// plain cast is asked it.
    Buyback,
    /// With its multikicker cost paid up to this many times; the number
    /// question that follows may ask for fewer.
    Multikicked(u32),
    /// With its replicate cost paid this many times.
    Replicated(u32),
}

/// How often a replicate price is tried at most; a board runs out far sooner.
const MOST_REPLICATES: u32 = 50;

/// The most replicate prices shown for a card: once, and as often as the
/// lands pay. The number question asks for less out of the same taps.
fn replications(greatest: u32) -> impl Iterator<Item = u32> {
    (1..=greatest).filter(move |&n| n == 1 || n == greatest)
}

/// Whether the engine's list leaves a way at this printed price. Cyclonic
/// Rift with nothing to bounce is castable only overloaded, so `{1}{U}` tapped
/// for would stand before a mode question it pays for nothing on. A card the
/// list says nothing about stands, and so does a face-down cast, which has
/// its own price.
pub(super) fn stands(legal: &LegalActions, plain: &Reach) -> bool {
    let mut ways = legal
        .cast_ways
        .iter()
        .filter(|(id, _)| *id == plain.object)
        .peekable();
    plain.face_down
        || ways.peek().is_none()
        || ways.any(|(_, way)| way.cost.with_x(0) == plain.plan.cost)
}

/// Every reach beside `plain` the lands can pay. `pay` plans a whole price
/// for a card, with nothing further added to it.
pub(super) fn ways(
    view: &PlayerView,
    legal: &LegalActions,
    plain: &[Reach],
    pay: &dyn Fn(ObjectId, CardIdentity, ManaCost, CastModeKind) -> Option<Plan>,
) -> Vec<Reach> {
    let mut out: Vec<Reach> = Vec::new();
    for (id, desc) in &legal.cast_ways {
        // The printed cost, a face-down cast and flashback have reaches of
        // their own.
        if matches!(
            desc.kind,
            CastModeKind::Normal | CastModeKind::Disguise | CastModeKind::Flashback
        ) {
            continue;
        }
        let Some((card, from)) = locate(view, *id) else {
            continue;
        };
        // The visible front is not necessarily the face this route casts.
        // Read timing and mandatory costs from the announced face, while the
        // reach keeps the front identity for locating and displaying the card.
        let route_card = match desc.kind {
            CastModeKind::LibraryTopLife { face, .. } | CastModeKind::Face(face) => CardIdentity {
                face: u8::try_from(face).unwrap_or(u8::MAX),
                ..card
            },
            _ => card,
        };
        if !baylee_ai::spell_can_be_cast_now(view, legal, *id, route_card) {
            continue;
        }
        let Some(plan) = pay(*id, card, desc.cost.with_x(0), desc.kind) else {
            continue;
        };
        // One option a price: the mode question says which way, and a way
        // at the printed price is the printed reach's already. Library faces
        // and kickers can share a remaining mana price while carrying very
        // different lives, targets and effects, so those routes stay distinct.
        let same = |reach: &Reach| {
            reach.object == *id
                && reach.plan.cost == plan.cost
                && (!matches!(desc.kind, CastModeKind::LibraryTopLife { .. })
                    || reach.way == Some(Way::Mode(desc.kind)))
        };
        if plain.iter().chain(&out).any(same) {
            continue;
        }
        out.push(Reach {
            object: *id,
            card,
            from,
            face_down: false,
            way: Some(Way::Mode(desc.kind)),
            plan,
            delve: 0,
        });
    }
    let pool_bases = pool_base_reaches(view, legal, plain);
    for reach in plain
        .iter()
        .filter(|reach| !reach.face_down)
        .chain(&pool_bases)
    {
        let Some(face) = baylee_cards::by_index(reach.card.index)
            .and_then(|def| def.faces.get(usize::from(reach.card.face)))
        else {
            continue;
        };
        let with = |way: Way, plan: Plan| Reach {
            way: Some(way),
            plan,
            ..reach.clone()
        };
        kicker_ways(reach, face, pay, &mut out);
        if let Some(buyback) = face.buyback {
            let mana = buyback.mana.with_less_generic(legal.buyback_less);
            if mana != ManaCost::ZERO {
                let bought = reach.plan.cost.combine(&mana);
                out.extend(
                    pay(reach.object, reach.card, bought, CastModeKind::Normal)
                        .map(|plan| with(Way::Buyback, plan)),
                );
            }
        }
        for (each, way) in [
            (face.multikicker, Way::Multikicked as fn(u32) -> Way),
            (face.replicate, Way::Replicated),
        ] {
            let Some(each) = each else {
                continue;
            };
            let priced = repeated(reach.plan.cost, each, &|cost| {
                pay(reach.object, reach.card, cost, CastModeKind::Normal)
            });
            out.extend(
                priced
                    .into_iter()
                    .map(|(times, plan)| with(way(times), plan)),
            );
        }
    }
    out
}

/// Synthesizes base `Reach` entries for pool-payable spells in `legal.castable`
/// so kicker, buyback, multikicker, and replicate raises needing extra land taps
/// are still offered alongside the pool-paid base cast.
fn pool_base_reaches(view: &PlayerView, legal: &LegalActions, plain: &[Reach]) -> Vec<Reach> {
    let me = baylee_client_core::decision::resource_player(view);
    let mut pool_bases = Vec::new();
    for &id in &legal.castable {
        if plain
            .iter()
            .any(|reach| reach.object == id && !reach.face_down)
        {
            continue;
        }
        let Some((card, from)) = locate(view, id) else {
            continue;
        };
        if !baylee_ai::spell_can_be_cast_now(view, legal, id, card) {
            continue;
        }
        let Some(mut cost) = super::base_cost(view, id, card) else {
            continue;
        };
        if from == ReachFrom::CommandZone
            && let Some(casts) = view
                .seat(me)
                .and_then(|seat| seat.commanders.iter().find(|c| c.object == id))
                .map(|c| c.casts)
        {
            cost = cost.with_more_generic(casts.saturating_mul(2));
        }
        let total = baylee_ai::spell_price(
            view,
            id,
            Some(card),
            legal,
            CastModeKind::Normal,
            cost.with_x(0),
        );
        let after_delve = baylee_ai::less_delve(view, id, card, total);
        let delve = total
            .generic_total()
            .saturating_sub(after_delve.generic_total());
        let synthetic = Reach {
            object: id,
            card,
            from,
            face_down: false,
            way: None,
            plan: Plan {
                steps: Vec::new(),
                cost: after_delve,
            },
            delve,
        };
        if stands(legal, &synthetic) {
            pool_bases.push(synthetic);
        }
    }
    pool_bases
}

/// Optional kicker raises on top of an ordinary cast: single kicker or any
/// payable non-empty subset of dual/multi kicker options.
fn kicker_ways(
    reach: &Reach,
    face: &baylee_cards::dsl::FaceDef,
    pay: &dyn Fn(ObjectId, CardIdentity, ManaCost, CastModeKind) -> Option<Plan>,
    out: &mut Vec<Reach>,
) {
    if face.kicked_targets.is_some() {
        return;
    }
    let with = |way: Way, plan: Plan| Reach {
        way: Some(way),
        plan,
        ..reach.clone()
    };
    if face.additional_costs.len() == 1 {
        let extra = face.additional_costs[0];
        if extra.parts.is_empty() && extra.mana != ManaCost::ZERO {
            let kicked = reach.plan.cost.combine(&extra.mana);
            out.extend(
                pay(reach.object, reach.card, kicked, CastModeKind::Normal)
                    .map(|plan| with(Way::Kicker, plan)),
            );
        }
        return;
    }
    if face.additional_costs.len() > 1 {
        let count = face.additional_costs.len().min(4);
        for mask in 1_u8..(1_u8 << count) {
            let valid = (0..count).all(|idx| {
                (mask & (1_u8 << idx)) == 0
                    || (face.additional_costs[idx].parts.is_empty()
                        && face.additional_costs[idx].mana != ManaCost::ZERO)
            });
            if !valid {
                continue;
            }
            let kicked = (0..count)
                .filter(|idx| (mask & (1_u8 << idx)) != 0)
                .fold(reach.plan.cost, |cost, idx| {
                    cost.combine(&face.additional_costs[idx].mana)
                });
            out.extend(
                pay(reach.object, reach.card, kicked, CastModeKind::Normal)
                    .map(|plan| with(Way::KickerMask(mask), plan)),
            );
        }
    }
}

/// The prices of a cost paid any number of times on top of `base`: once, and
/// as often as `pay` reaches, each with the taps that pay it.
fn repeated(
    base: ManaCost,
    each: ManaCost,
    pay: &dyn Fn(ManaCost) -> Option<Plan>,
) -> Vec<(u32, Plan)> {
    let price = |times: u32| base.combine_n(&each, times);
    let greatest = (1..=MOST_REPLICATES)
        .take_while(|&times| pay(price(times)).is_some())
        .last()
        .unwrap_or(0);
    replications(greatest)
        .filter_map(|times| Some((times, pay(price(times))?)))
        .collect()
}

/// The card `id` is, and where it would be cast from.
fn locate(view: &PlayerView, id: ObjectId) -> Option<(CardIdentity, ReachFrom)> {
    if let Some(card) = baylee_client_core::decision::hand(view)
        .iter()
        .find(|card| card.id == id)
    {
        return Some((card.card, ReachFrom::Hand));
    }
    let in_zone = |zones: &[Vec<baylee_view::PublicObject>]| {
        zones
            .iter()
            .flatten()
            .find(|object| object.id == id)
            .and_then(|object| object.card)
    };
    in_zone(&view.command)
        .map(|card| (card, ReachFrom::CommandZone))
        .or_else(|| in_zone(&view.graveyards).map(|card| (card, ReachFrom::Graveyard)))
        .or_else(|| in_zone(&view.exile).map(|card| (card, ReachFrom::Exile)))
        .or_else(|| {
            view.library_tops
                .iter()
                .find(|object| object.id == id)
                .and_then(|object| object.card)
                .map(|card| (card, ReachFrom::LibraryTop))
        })
        .or_else(|| {
            view.looking_at
                .iter()
                .find(|object| object.id == id)
                .and_then(|object| object.card)
                .map(|card| (card, ReachFrom::OutsideGame))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No printed card in the pool has multikicker, so its prices are read
    /// here off a pay that stands for six lands: the spell's {1} and {1}{G}
    /// as often as they reach, which is twice, and the number question asks
    /// for fewer out of the same taps.
    #[test]
    fn a_repeated_cost_is_priced_once_and_as_often_as_the_lands_pay() {
        let six = |cost: ManaCost| {
            (cost.cmc() <= 6).then_some(Plan {
                steps: Vec::new(),
                cost,
            })
        };
        let base = ManaCost::parse("{1}");
        let each = ManaCost::parse("{1}{G}");
        let prices: Vec<(u32, String)> = repeated(base, each, &six)
            .into_iter()
            .map(|(times, plan)| (times, plan.cost.to_string()))
            .collect();
        assert_eq!(
            prices,
            [(1, "{2}{G}".to_string()), (2, "{3}{G}{G}".to_string())]
        );
        let none = |_: ManaCost| None;
        assert!(repeated(base, each, &none).is_empty());
    }
}
