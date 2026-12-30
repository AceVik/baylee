//! Which activated ability to use, and which cannot be used at all.
//!
//! The agent used to use none. The comment standing where this decision
//! belongs said that blind activation "loops on free no-op abilities", which
//! is true of one shape of ability and was being taken as a reason to skip
//! every shape — including the eight fetchlands and seven planeswalkers in
//! the acceptance decks. A fetchland nobody cracks is a land that makes no
//! mana at all, and a planeswalker nobody ticks is a card that does nothing
//! for the rest of the game.
//!
//! So the loop is ruled out by the **cost** instead of by abstention. Paying
//! a cost that taps, sacrifices, discards, exiles, bounces, spends life or
//! spends mana changes the state [`LegalActions`] is computed from, so the
//! same handle is either gone or unaffordable the next time the seat has
//! priority. Only a cost that is free *and* has no parts leaves the offer
//! exactly as it was, and that is the one shape refused outright — a
//! printed `{0}` among them ([`pays_mana`]), with two shapes excepted
//! whose worth runs out on its own ([`settles`]).
//!
//! The next time the seat has priority is after the ability resolves only
//! if the seat lets it: an activation still on the stack has changed
//! nothing the view shows, so the same ability is never taken again while
//! it waits there ([`on_the_stack`]).
//!
//! What is *worth* activating is [`crate::worth`]'s question: the ability's
//! effects at their best target, less what its cost gives up, on this
//! board. It replaced a whitelist of effects that are gains wherever they
//! land — a draw, a token, a search — which could not take anything whose
//! worth depends on its target or its cost: no Wasteland, Maze of Ith,
//! Recurring Nightmare or equip was ever activated. What the measure cannot
//! read it leaves alone, as the whitelist did, so a new mechanic is inert
//! rather than misplayed.

use baylee_cards_dsl::{AbilityDef, Cost, CostPart, Duration, Effect, Filter};
use baylee_core::ids::ObjectId;
use baylee_core::mana::ManaCost;
use baylee_core::types::TypeSet;
use baylee_engine::choice::LegalActions;
use baylee_view::{PlayerView, PublicObject, StackItem};

use crate::worth::{Origin, THRESHOLD};

mod exile_grant;
mod floating;
mod payment;

pub(crate) use floating::float_for;

/// The ability to activate now, as one of the offered `(source, index)`
/// handles — or `None`, which is most of the time.
///
/// A fetchland first, because it is the one activation that changes what
/// the seat can *pay* with; the caller asks [`fetch`] on its own earlier for
/// that reason, and it stays here so that this function is the whole
/// policy. Then the shallow profiles' loyalty rule ([`loyalty`]), which is a
/// designed difference and not a gap. Then the offered activation worth the
/// most on this board, when it is worth [`THRESHOLD`] net of its cost — a
/// deep profile's loyalty ability among them, at no threshold, since
/// loyalty is a price this measure already charges.
#[must_use]
pub(crate) fn choose(
    view: &PlayerView,
    legal: &LegalActions,
    agent: &crate::HeuristicAgent,
) -> Option<(ObjectId, u32)> {
    fetch(view, legal)
        .or_else(|| {
            if agent.profile.lookahead > 0 {
                None
            } else {
                loyalty(view, legal)
            }
        })
        .or_else(|| best(view, legal, agent, 0))
        .or_else(|| {
            // While both generals guard the emperor, send otherwise
            // idle creatures to the front. Keep them once a flank opens.
            let ring = view.table?.emperor?;
            if view.seat != baylee_view::EmperorTable::emperor(view.seat)
                || !ring.adjacent.get(usize::from(view.seat.get()))?.is_empty()
            {
                return None;
            }
            legal
                .abilities
                .iter()
                .copied()
                .find(|&(_, index)| index == baylee_engine::choice::DEPLOY_CREATURE)
        })
}

/// A game-saving activation that cannot wait for the ordinary development
/// window. Skip fetch-first ordering: an ordinary fetch must not hide a Ring
/// of Ma'rûf that prevents losing to this turn's draw.
pub(crate) fn urgent(
    view: &PlayerView,
    legal: &LegalActions,
    agent: &crate::HeuristicAgent,
) -> Option<(ObjectId, u32)> {
    best(view, legal, agent, crate::worth::LETHAL)
}

/// The offered activation worth the most, when it is worth taking.
fn best(
    view: &PlayerView,
    legal: &LegalActions,
    agent: &crate::HeuristicAgent,
    minimum: i64,
) -> Option<(ObjectId, u32)> {
    legal
        .abilities
        .iter()
        .copied()
        .filter_map(|(source, index)| {
            if index == baylee_engine::choice::TURN_FACE_UP {
                let worth = agent.turn_face_up_worth(view, source)?;
                return (worth > THRESHOLD.max(minimum)).then_some((worth, (source, index)));
            }
            if index == baylee_engine::choice::PLOT_CARD {
                if legal.castable_once_paid(source) {
                    return None;
                }
                let worth = 120_i64;
                return (worth > THRESHOLD.max(minimum)).then_some((worth, (source, index)));
            }
            if on_the_stack(view, source, index) {
                return None;
            }
            if let Some(slot) = baylee_engine::choice::granted_slot(index)
                && let Some(worth) = graveyard_grant_worth(view, source, slot, None)
            {
                return (worth > THRESHOLD.max(minimum)).then_some((worth, (source, index)));
            }
            if let Some(slot) = baylee_engine::choice::granted_slot(index)
                && let Some(worth) = exile_grant::worth(view, source, slot)
            {
                return (worth > THRESHOLD.max(minimum)).then_some((worth, (source, index)));
            }
            let def = printed(view, source, index)?;
            if !payment::reachable(view, legal, source, def) {
                return None;
            }
            let floor = match def {
                AbilityDef::Loyalty { .. } if agent.profile.lookahead == 0 => return None,
                AbilityDef::Loyalty { .. } => 0,
                AbilityDef::Unearth { .. } | AbilityDef::Encore { .. } => THRESHOLD,
                _ => {
                    let (cost, effects) = activated(def)?;
                    if !consumes(cost) && !settles(effects) {
                        return None;
                    }
                    if agent.profile.plays(crate::AIProfile::RENEWABLE_RUN_CHARGES)
                        && crate::growth::enough_for(view, effects)
                    {
                        return None;
                    }
                    THRESHOLD
                }
            };
            let worth = agent.activation_worth(view, Origin::of(view, source), def)?;
            (worth > floor.max(minimum)).then_some((worth, (source, index)))
        })
        .max_by_key(|(worth, handle)| (*worth, std::cmp::Reverse(*handle)))
        .map(|(_, handle)| handle)
}

/// The offered activation worth least to the seat `view` belongs to, aimed
/// at what is worth least to it, when that is a loss of more than
/// [`THRESHOLD`]; `None` otherwise, which is most of the time.
///
/// What a controller activates for a player it plays against (CR 724.5,
/// [`crate::controlled`]): `view` is that player's side of the table, so the
/// measure that weighs this seat's own activations weighs theirs, and the
/// one taken is the one that costs them most — a sacrifice outlet fed their
/// own creature, a burn ability pointed at their own face. Only an ability
/// whose cost consumes something is taken, loyalty included, so the same
/// offer cannot come back unchanged; a free one this seat would take for
/// itself ([`settles`]) is a gain for them and never a loss.
pub(crate) fn against(
    view: &PlayerView,
    legal: &LegalActions,
    agent: &crate::HeuristicAgent,
) -> Option<(ObjectId, u32)> {
    legal
        .abilities
        .iter()
        .copied()
        .filter_map(|(source, index)| {
            if on_the_stack(view, source, index) {
                return None;
            }
            let def = printed(view, source, index)?;
            if !payment::reachable(view, legal, source, def) {
                return None;
            }
            if !matches!(def, AbilityDef::Loyalty { .. }) && !consumes(activated(def)?.0) {
                return None;
            }
            let worth = agent.activation_worth_at(
                view,
                Origin::of(view, source),
                def,
                crate::worth::Pick::Worst,
            )?;
            (worth < -THRESHOLD).then_some((worth, (source, index)))
        })
        .min_by_key(|(worth, handle)| (*worth, *handle))
        .map(|(_, handle)| handle)
}

/// Whether an earlier activation of this very ability — the same source,
/// the same index — is still on the stack, waiting to resolve.
///
/// The agent judges an ability on the board the view shows, and the view
/// does not show an effect before it resolves. So while one activation
/// waits, the next one is judged on the same board as the first, is worth
/// just as much, and is taken again: Hopping Automaton and Flowstone
/// Hellion put their `{0}` ability on the stack thousands of times in one
/// priority round, and the game never moved (self-play mac-d001). Passing
/// instead lets it resolve, and the next activation is judged on the board
/// the first one left.
///
/// Nothing is lost by it. After the ability resolves the active player gets
/// priority again (CR 117.3b), and whatever it was answering is still on
/// the stack below it, so a second activation in response to the same spell
/// is only one round of passes later. The one play it gives up is stacking
/// several activations before anybody can answer the first, which the
/// agent has no reason to want yet. Mana abilities need no exception: they
/// never use the stack (CR 605.3b), and they are tapped by the payment
/// paths, never here. An ability whose source has no card names no
/// [`AbilityRef`](baylee_core::ids::AbilityRef) on the stack, and there any
/// ability of the same source counts, which errs toward passing.
pub(crate) fn on_the_stack(view: &PlayerView, source: ObjectId, index: u32) -> bool {
    view.stack.iter().any(|o| match o.stack_item {
        Some(StackItem::Ability {
            source: from,
            ability,
            ..
        }) => from == source && ability.is_none_or(|a| a.index == index),
        _ => false,
    })
}

/// Whether taking a free ability again and again must come to rest: the
/// two shapes whose worth runs out by itself, so that a free cost is taken
/// for them where it is refused for everything else.
///
/// **An equip.** Moving an equipment is worth what it gives where it goes
/// less what it gave where it hung ([`crate::worth`]'s `attach`), a
/// difference, so a move back is the move there with its sign turned and
/// only one of the two can clear [`THRESHOLD`]. Shuko went back and forth
/// between two creatures for ever while that difference counted the attack
/// the creature it went to could make and not the one the creature it left
/// could make just as well.
///
/// **A pump of the source itself until end of turn.** It is worth the
/// damage it adds to this turn's attack, and with [`on_the_stack`] each one
/// is judged on the board the last one left: the damage has to grow every
/// time, and it cannot grow past the defender's life, while a pump that
/// takes the toughness to nothing is worth losing the creature.
///
/// Anything else free is refused, because nothing bounds it: an effect the
/// view does not show (a scry) is worth exactly as much after it resolves.
fn settles(effects: &[Effect]) -> bool {
    !effects.is_empty()
        && (effects
            .iter()
            .all(|e| matches!(e, Effect::AttachSelf { .. }))
            || effects.iter().all(|e| {
                matches!(
                    e,
                    Effect::PumpFilter {
                        filter: Filter::This,
                        controlled_by: None,
                        duration: Duration::UntilEndOfTurn,
                        ..
                    }
                )
            }))
}

/// The [`AbilityDef`] an offered handle names, when a card prints one.
///
/// Inherited printed grants are resolved through their stable identity and
/// donor definition. Synthetic actions without such a definition, including
/// prepared casts, return `None`. Hand sources are also outside this lookup:
/// [`PlayerView::object`] does not reach the hand.
pub(crate) fn printed(
    view: &PlayerView,
    object: ObjectId,
    index: u32,
) -> Option<&'static AbilityDef> {
    if let Some(object) = view.object(object) {
        if let Some(slot) = baylee_engine::choice::granted_slot(index) {
            let grant = object.grant(slot)?;
            let rules = grant.rules?;
            return baylee_cards::by_index(rules.card)?
                .abilities_for_face(usize::from(rules.face))
                .get(usize::try_from(grant.ability?).ok()?);
        }
        return printed_list(object).get(usize::try_from(index).ok()?);
    }
    let held = baylee_client_core::decision::known_cards(view).find(|c| c.id == object)?;
    baylee_cards::by_index(held.card.index)?
        .abilities_for_face(usize::from(held.card.face))
        .get(usize::try_from(index).ok()?)
}

/// The list an object's abilities are printed on, which is what an offered
/// index counts into.
///
/// Read from `rules` and not from `card`, because the two part for a copy:
/// a Glasspool Mimic that entered as a Werefox Bodyguard is still a Mimic
/// underneath and has the Fox's abilities (CR 707.2), and the engine offers
/// them as indices into the Fox's list (#214). A token copy has no card at
/// all and a `rules` all the same, so its abilities are read here too. A
/// registry token has no `rules`: its text is its definition's (CR 111.3),
/// which `token` names — a Treasure read as printing nothing until #223.
/// Face down it has no text at all (CR 708.2).
pub(crate) fn printed_list(object: &PublicObject) -> &'static [AbilityDef] {
    if let Some(rules) = object.rules {
        return baylee_cards::by_index(rules.card)
            .map_or(&[], |def| def.abilities_for_face(usize::from(rules.face)));
    }
    if let Some(card) = object.card.filter(|_| !object.status.is_face_down()) {
        return baylee_cards::by_index(card.index)
            .map_or(&[], |def| def.abilities_for_face(usize::from(card.face)));
    }
    object
        .token
        .filter(|_| !object.status.is_face_down())
        .and_then(baylee_cards::tokens::by_token_id)
        .map_or(&[], |token| token.abilities)
}

/// The activation cost and effects of an ability, for the two shapes that
/// have both. Loyalty is deliberately not one of them — its cost is a
/// loyalty delta the engine has already checked.
fn activated(def: &'static AbilityDef) -> Option<(&'static Cost, &'static [Effect])> {
    match def {
        AbilityDef::Activated {
            cost,
            effects,
            mana_ability,
            ..
        }
        | AbilityDef::ActivatedConditional {
            cost,
            effects,
            mana_ability,
            ..
        } => (!*mana_ability).then_some((cost, *effects)),
        _ => None,
    }
}

/// Whether paying this cost changes something the next [`LegalActions`] is
/// built from.
///
/// This is the whole anti-loop argument, and it is about the cost rather
/// than the effect because an effect can be legitimately invisible — a scry
/// changes nothing a view shows — while a cost never is.
///
/// [`CostPart::PayLifeX`] is left out on purpose: X may be zero, and a cost
/// that may be nothing is not a cost that limits anything.
///
/// The `match` is **exhaustive with no wildcard**, and it is written that way
/// because the list it replaces was a `matches!` that had gone one part
/// short. `TapOther` was added for the convoke lands and nothing here
/// classified it, so Earthcraft — whose whole cost is "Tap an untapped
/// creature you control", with no mana and no `{T}` of its own — came out as
/// a cost that consumes nothing, and the house AI declined to untap a basic
/// land with it for as long as the card existed. A positive list answers a
/// new variant with silence; a `match` answers it with a compile error.
fn consumes(cost: &Cost) -> bool {
    pays_mana(&cost.mana)
        || cost.parts.iter().any(|part| match part {
            CostPart::TapSelf
            | CostPart::UntapSelf
            | CostPart::SacrificeSelf
            | CostPart::SacrificeGrantor
            | CostPart::Sacrifice(_)
            | CostPart::ExilePermanent(_)
            | CostPart::Discard(_)
                    | CostPart::DiscardRandom
                    | CostPart::DiscardHand
                    | CostPart::DiscardLastDrawnThisTurn
        | CostPart::PayEnergy(_)
        | CostPart::PayEnergyX
            | CostPart::DiscardSelf
            | CostPart::ExileSelf
            | CostPart::PutSelfOnLibraryBottom
            | CostPart::Do(_)
            | CostPart::ExileFromHand(_)
            | CostPart::ReturnSelfToHand
            | CostPart::PayLife(_)
            | CostPart::RemoveCounterSelf { .. }
            // A number the seat announces, and the agent announces the
            // smallest one it is offered — so this alone would take nothing
            // off and repeat for ever. It is `true` because every cost in
            // the pool that carries it also carries a `{T}` or a mana part,
            // and because the conservative answer to "can this repeat?" is
            // the one that does not hang the game.
            | CostPart::RemoveCounterSelfX { .. }
            | CostPart::RemoveAnyCounter { .. }
            | CostPart::RemoveAnyCounterX { .. }
            // A counter put **on** the source changes the source, so the
            // next offer is built from a different board. The bound is the
            // counter rather than the cost: Devoted Druid's -1/-1s reach its
            // toughness and a state-based action takes it away, and Wall of
            // Roots carries an activation limit beside it.
            | CostPart::PutCounterSelf { .. }
            // A creature that paid is a creature that cannot pay again, and
            // it is the *board* that shrinks rather than the source — which
            // is the same limit, read one permanent over.
            | CostPart::TapOther(_)
            | CostPart::Crew(_) | CostPart::Saddle(_)
            // A permanent returned to a hand leaves the battlefield, so the
            // board shrinks the same way — more so than a tap, which leaves
            // the permanent where it was.
            | CostPart::ReturnToHand(_)
            | CostPart::ReturnUnblockedAttacker
            // A card exiled out of the graveyard is gone for good, so the
            // pile that pays for the next activation is one card shorter.
            | CostPart::ExileFromGraveyard(_)
            | CostPart::MoveCard(_)
            | CostPart::UntapOther(_)
            | CostPart::ExileFromSingleGraveyard { .. }
            | CostPart::Forage
            | CostPart::CollectEvidence(_)
            | CostPart::ExileForSymbols { .. }
            | CostPart::Teamwork(_)
            | CostPart::BeholdAndExile(_)
            | CostPart::CraftMaterials { .. }
            | CostPart::PutCounterOnOther { .. }
            | CostPart::RevealChosenPlayer => true,
            CostPart::ExileTopOfLibrary(n) => *n > 0,
            CostPart::Waterbend(n) => *n > 0,
            CostPart::TapN { count, .. } => *count > 0,
            CostPart::Either(a, b) => consumes(a) && consumes(b),
            // Exerting again is legal and adds no further untap penalty.
            CostPart::ExertSelf
            | CostPart::WaterbendX
            | CostPart::Behold(_)
            | CostPart::RevealFromHand(_)
            | CostPart::RevealFromHandX(_)
            | CostPart::RevealSelfFromHand
            | CostPart::PayLifeX
            | CostPart::PayCommanderColors
            | CostPart::PayAttachedManaCost
            | CostPart::TapX(_)
            | CostPart::SacrificeX(_)
            | CostPart::DiscardX(_)
            | CostPart::ExileFromGraveyardX(_)
            | CostPart::DealDamageToYou(_)
            | CostPart::SacrificeAll(_) => false,
        })
}

/// Whether a mana cost asks for any mana.
///
/// Not `!= ManaCost::ZERO`, which is what this was: a printed `{0}` is a
/// cost with one generic symbol of zero, which is not the same data as a
/// cost with no symbols at all (Lightning Greaves says why it is written
/// the other way). So every `{0}:` ability — Hopping Automaton, Flowstone
/// Hellion, Shuko's equip — passed for a cost that spends something, and
/// nothing bounded how often it was taken ([`settles`] now does for those
/// three). An `{X}` is still counted as mana, as it was: the agent names
/// the largest X the pool pays.
fn pays_mana(mana: &ManaCost) -> bool {
    mana.cmc() > 0 || mana.has_variable()
}

/// The union of the designated commander cards, independent of their current zones.
pub(crate) fn commander_color_count(view: &PlayerView) -> Option<u16> {
    let commanders = &view.seat(view.seat)?.commanders;
    if commanders.is_empty() {
        return None;
    }
    let mut colors = baylee_core::color::ColorSet::EMPTY;
    for commander in commanders {
        colors = colors.union(baylee_cards::by_index(commander.card?.index)?.color_identity);
    }
    Some(u16::from(colors.len()))
}

/// Whether the life this cost asks for is life the seat can spare.
///
/// The `+ 5` is the same margin the pay-life-or-enter-tapped answer uses;
/// a second threshold for the same question would be two numbers to keep
/// in step.
pub(crate) fn life_ok(view: &PlayerView, cost: &Cost) -> bool {
    let need = cost.parts.iter().fold(0u16, |sum, part| match part {
        CostPart::PayLife(n) | CostPart::DealDamageToYou(n) => sum.saturating_add(*n),
        _ => sum,
    });
    let commander_parts = cost
        .parts
        .iter()
        .filter(|part| **part == CostPart::PayCommanderColors)
        .count();
    let need = if commander_parts > 0 {
        let Some(colors) = commander_color_count(view) else {
            return false;
        };
        need.saturating_add(
            colors.saturating_mul(u16::try_from(commander_parts).unwrap_or(u16::MAX)),
        )
    } else {
        need
    };
    if cost
        .parts
        .iter()
        .any(|p| matches!(p, CostPart::Either(a, b) if !life_ok(view, a) && !life_ok(view, b)))
    {
        return false;
    }
    need == 0
        || view
            .seat(view.seat)
            .is_some_and(|s| s.life > i32::from(need) + 5)
}

/// The fetchland to crack, if one is offered.
///
/// It gets its own pass rather than a place in `best` because it is
/// not merely good: a land that sacrifices itself to search is a land that
/// makes no mana until it does, and cracking it is what turns a dead card
/// into a source. Nothing else the agent can activate changes what it can
/// pay with.
pub(crate) fn fetch(view: &PlayerView, legal: &LegalActions) -> Option<(ObjectId, u32)> {
    legal.abilities.iter().copied().find(|&(source, index)| {
        let Some(object) = view.object(source) else {
            return false;
        };
        if !object.types.contains(TypeSet::LAND) {
            return false;
        }
        let Some(def) = printed(view, source, index) else {
            return false;
        };
        let Some((cost, effects)) = activated(def) else {
            return false;
        };
        cost.parts.contains(&CostPart::SacrificeSelf)
            && effects
                .iter()
                .any(|e| matches!(e, Effect::SearchLibrary { .. }))
            && life_ok(view, cost)
    })
}

/// The loyalty ability to use, out of what is offered.
///
/// The ultimate first: the engine offers a negative ability only when the
/// walker can pay for it, so an offered ultimate is one that resolves.
/// Otherwise the largest plus. Never the small minus that happens to be
/// affordable — taking a −1 every turn because it is the only thing on
/// offer walks the planeswalker into the graveyard for effects the agent
/// cannot yet weigh.
///
/// The ultimate is read off the **card**, not off the offer, which is the
/// difference between "the ability with the biggest cost this walker
/// prints" and "the most negative thing available right now". The second
/// reading is how a walker at three loyalty spends itself down to nothing.
fn loyalty(view: &PlayerView, legal: &LegalActions) -> Option<(ObjectId, u32)> {
    let mut best: Option<((ObjectId, u32), i8)> = None;
    for &(source, index) in &legal.abilities {
        let Some(AbilityDef::Loyalty { cost, .. }) = printed(view, source, index) else {
            continue;
        };
        // How far to take a "−X" is weighed, not read off the card.
        if *cost == AbilityDef::LOYALTY_MINUS_X {
            continue;
        }
        // Is this the walker's own ultimate — the most expensive thing it
        // prints, whether or not anything else is on offer today?
        let ultimate = view.object(source).is_some_and(|o| {
            printed_list(o)
                .iter()
                .filter_map(|a| match a {
                    AbilityDef::Loyalty { cost, .. } if *cost != AbilityDef::LOYALTY_MINUS_X => {
                        Some(*cost)
                    }
                    _ => None,
                })
                .min()
                == Some(*cost)
        });
        if ultimate {
            return Some((source, index));
        }
        if *cost >= 0 && best.is_none_or(|(_, seen)| *cost > seen) {
            best = Some(((source, index), *cost));
        }
    }
    best.map(|(handle, _)| handle)
}

/// Evaluates a granted Encore or Embalm ability on a card in the seat's graveyard.
pub(super) fn graveyard_grant_worth(
    view: &PlayerView,
    source: ObjectId,
    slot: u32,
    mana_override: Option<ManaCost>,
) -> Option<i64> {
    let grave = view.graveyards.get(usize::from(view.seat.get()))?;
    let obj = grave.iter().find(|o| o.id == source)?;
    let grant = obj.grant(slot)?;
    let is_encore = grant
        .rules
        .and_then(|rules| {
            let def = baylee_cards::by_index(rules.card)?;
            let ab = def
                .abilities_for_face(usize::from(rules.face))
                .get(usize::try_from(grant.ability?).ok()?)?;
            Some(ability_grants_encore(ab))
        })
        .unwrap_or(false);
    let cost_mana = mana_override.or_else(|| {
        let card = obj.card?;
        baylee_cards::by_index(card.index)?
            .faces
            .get(usize::from(card.face))
            .map(|f| f.mana_cost)
    })?;
    let mana_cost_worth = i64::from(cost_mana.cmc()) * 40 + 50;
    let p = i64::from(obj.power.unwrap_or(0).max(0));
    let t = i64::from(obj.toughness.unwrap_or(0).max(0));
    if is_encore {
        let opponents = view
            .seats
            .iter()
            .filter(|s| s.player != view.seat && !s.has_lost())
            .count() as i64;
        if opponents == 0 {
            return None;
        }
        Some(opponents * (p * 120 + 80) - mana_cost_worth)
    } else {
        Some(p * 120 + t * 60 + 100 - mana_cost_worth)
    }
}

fn ability_grants_encore(ab: &AbilityDef) -> bool {
    use baylee_cards_dsl::Modifier;
    match ab {
        AbilityDef::Static(sa) => matches!(sa.modifier, Modifier::GrantsEncoreManaCost),
        AbilityDef::Spell { effects, .. }
        | AbilityDef::Activated { effects, .. }
        | AbilityDef::ActivatedConditional { effects, .. }
        | AbilityDef::Triggered { effects, .. }
        | AbilityDef::Loyalty { effects, .. } => {
            let mut found = false;
            Effect::walk(effects, &mut 0, &mut |eff| {
                if let Effect::CreateContinuousEffect { modifier, .. }
                | Effect::ModifyTargets { modifier, .. } = eff
                {
                    found |= matches!(modifier, Modifier::GrantsEncoreManaCost);
                }
            });
            found
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests;
