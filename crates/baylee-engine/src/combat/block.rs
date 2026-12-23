//! Declaring blockers: who may block what, the offer, the rules effects add (CR 509.1), and recording a block.

use super::{historical_defending_player, landwalk_removed};
use crate::object::{GameObject, Status};
use crate::state::GameState;
use baylee_cards_dsl::KeywordSet as K;
use baylee_core::color::Color;
use baylee_core::generated::subtypes::land;
use baylee_core::ids::{ObjectId, PlayerId, SubtypeId};
use baylee_core::types::TypeSet;

/// Whether `b` could block anything at all for `defending`: the half of
/// [`can_block`] that asks only about the blocker.
fn ready_to_block(state: &GameState, b: &GameObject, defending: PlayerId) -> bool {
    b.zone == crate::zone::Zone::Battlefield
        && state.turn_member(b.controller, defending)
        && b.characteristics().types.contains(TypeSet::CREATURE)
        && !b.characteristics().types.contains(TypeSet::BATTLE)
        && !b.status.contains(Status::PHASED_OUT)
        && (!b.status.contains(Status::TAPPED)
            || crate::static_rules::blocks_while_tapped(state, b))
}

/// The permanents `defending` could declare as blockers at all, in
/// battlefield order: every one [`can_block`] might answer `true` for,
/// whatever the attacker.
///
/// The declare-blockers offer asks [`can_block`] of every candidate against
/// every attacker, so its candidates are worked out once, here, and not by
/// walking the whole battlefield per attacker. Over the battlefield that
/// step cost permanents × attackers — 168,000 permanents against 33,600
/// attackers took 18 s in one self-play game (r001 game 431) for a defender
/// with a handful of creatures — where over these it costs the defender's
/// untapped creatures × attackers.
#[must_use]
pub fn ready_blockers(state: &GameState, defending: PlayerId) -> Vec<ObjectId> {
    state
        .battlefield_seen()
        .filter(|id| {
            state
                .object(*id)
                .is_some_and(|b| ready_to_block(state, b, defending))
        })
        .collect()
}

/// Each basic landwalk and the land type it names (CR 702.14c, 305.6).
pub(super) const LANDWALKS: [(K, SubtypeId); 5] = [
    (K::PLAINSWALK, land::PLAINS),
    (K::ISLANDWALK, land::ISLAND),
    (K::SWAMPWALK, land::SWAMP),
    (K::MOUNTAINWALK, land::MOUNTAIN),
    (K::FORESTWALK, land::FOREST),
];

/// Whether `player` controls a land with land type `subtype`, as the
/// battlefield is now: projected types, phased-out permanents not there
/// at all (CR 702.26b).
#[must_use]
pub fn controls_land_of_type(state: &GameState, player: PlayerId, subtype: SubtypeId) -> bool {
    state.battlefield_seen().any(|id| {
        state.object(id).is_some_and(|land| {
            let chars = land.characteristics();
            land.controller == player
                && chars.types.contains(TypeSet::LAND)
                && chars.subtypes.contains(subtype)
        })
    })
}

/// Landwalk is read against this defender's lands; an as-though permission
/// ignores only its named walks while deciding whether the creature can block.
fn basic_landwalk_prevents_blocking(
    state: &GameState,
    attacker: &GameObject,
    defending: PlayerId,
) -> bool {
    let keywords = attacker.characteristics().keywords;
    let mut walks = LANDWALKS.iter().fold(K::EMPTY, |all, (walk, land)| {
        if keywords.contains(*walk) && controls_land_of_type(state, defending, *land) {
            all.union(*walk)
        } else {
            all
        }
    });
    if walks.is_empty() {
        return false;
    }
    for effect in state.effects.iter() {
        if let baylee_cards_dsl::Modifier::BlockableWithoutLandwalk(ignored) = effect.modifier
            && crate::effects::applies_to(state, effect, attacker)
        {
            walks = walks.difference(ignored);
        }
    }
    !walks.is_empty()
}

/// All landwalk restrictions, including chosen subtypes and as-though permissions.
fn landwalk_prevents_blocking(state: &GameState, a: &GameObject, defending: PlayerId) -> bool {
    let attacker = a.id;
    let ignore_landwalk = state.effects.iter().any(|effect| {
        matches!(
            effect.modifier,
            baylee_cards_dsl::Modifier::BlockableWithoutAnyLandwalk
        ) && crate::effects::applies_to(state, effect, a)
    });
    // Landwalk (CR 702.14c): unblockable while the *defending* player
    // controls a land of that type — that player's lands and nobody
    // else's, read as they are now (a land an effect made an Island is
    // one).
    if !ignore_landwalk && basic_landwalk_prevents_blocking(state, a, defending) {
        return true;
    }
    // The rest of the family (desertwalk, CR 702.14c): a land the effect's
    // filter describes, among the defending player's.
    !ignore_landwalk
        && state.effects.iter().any(|fx| {
            if let baylee_cards_dsl::Modifier::LandwalkOfSubtype { subtype, lands } = fx.modifier {
                return crate::effects::applies_to(state, fx, a)
                    && !landwalk_removed(state, a, fx.timestamp)
                    && state.battlefield_seen().any(|id| {
                        state.object(id).is_some_and(|land| {
                            land.controller == defending
                                && land.characteristics().types.contains(TypeSet::LAND)
                                && land.characteristics().subtypes.contains(subtype)
                                && crate::eval::matches_with_context(
                                    lands,
                                    state,
                                    land,
                                    fx.controller,
                                    crate::text_changes::RuleContext {
                                        source: fx.source.unwrap_or(attacker),
                                        text: state.effect_text(fx),
                                        resolved_name: None,
                                        resolved_subtype: None,
                                        reference: None,
                                        event_mana_value: None,
                                    },
                                )
                        })
                    });
            }
            if let baylee_cards_dsl::Modifier::LandwalkOf(who) = fx.modifier {
                return crate::effects::applies_to(state, fx, a)
                    && !landwalk_removed(state, a, fx.timestamp)
                    && crate::eval::borrowed::borrowed_landwalk_holds(
                        state, fx, who, attacker, defending,
                    );
            }
            let baylee_cards_dsl::Modifier::LandwalkMatching(filter) = fx.modifier else {
                return false;
            };
            crate::effects::applies_to(state, fx, a)
                && !landwalk_removed(state, a, fx.timestamp)
                && state.battlefield_seen().any(|id| {
                    state.object(id).is_some_and(|land| {
                        land.controller == defending
                            && land.characteristics().types.contains(TypeSet::LAND)
                            && crate::eval::matches(
                                filter,
                                state,
                                land,
                                fx.controller,
                                fx.source.unwrap_or(attacker),
                            )
                    })
                })
        })
}

/// Whether shadow on one side of the pair alone keeps `b` from blocking `a`
/// (CR 702.28b), and no ability lets `b` block as though it had shadow.
fn evaded_by_shadow(state: &GameState, a: &GameObject, b: &GameObject) -> bool {
    let shadow = |o: &GameObject| o.characteristics().keywords.contains(K::SHADOW);
    shadow(a) != shadow(b) && !(shadow(a) && crate::static_rules::blocks_despite_shadow(state, b))
}

/// Whether `a` flies over `b`, a creature with neither flying nor reach that no
/// ability lets block as though it had reach (CR 702.9b).
fn evaded_by_flying(state: &GameState, a: &GameObject, b: &GameObject) -> bool {
    let kw = |o: &GameObject, k| o.characteristics().keywords.contains(k);
    kw(a, K::FLYING)
        && !kw(b, K::FLYING)
        && !kw(b, K::REACH)
        && !crate::static_rules::blocks_as_though_with_reach(state, b, a)
}

/// Whether `defending` may block `attacker` with `blocker` (keyword
/// restrictions included): only a creature attacking that player or one of
/// their planeswalkers or battles, including either head in a shared
/// team turn (CR 509.1a, 802.4a, 805.10d).
#[must_use]
pub fn can_block(
    state: &GameState,
    defending: PlayerId,
    blocker: ObjectId,
    attacker: ObjectId,
) -> bool {
    let (Some(b), Some(a)) = (state.object(blocker), state.object(attacker)) else {
        return false;
    };
    // CR 509.1a, and at a table of several defending players 802.4a: a
    // defending player blocks only "creatures attacking that player, a
    // planeswalker that player controls". A creature not declared as an
    // attacker is asked only about its keywords (the pair's own half).
    // Both heads can block, but landwalk reads only the particular head
    // this creature is attacking (CR 805.10d–e).
    let attacked = if state.combat.defender_of(attacker).is_some() {
        let Some(player) = historical_defending_player(state, attacker) else {
            return false;
        };
        if !state.turn_member(player, defending) {
            return false;
        }
        player
    } else {
        defending
    };
    if !ready_to_block(state, b, defending)
        || a.zone != crate::zone::Zone::Battlefield
        || a.status.contains(Status::PHASED_OUT)
        || !a.characteristics().types.contains(TypeSet::CREATURE)
    {
        return false;
    }
    let kw =
        |o: &GameObject, k: baylee_cards_dsl::KeywordSet| o.characteristics().keywords.contains(k);
    // Shadow restricts both sides of the pair. It does not replace flying
    // or any other evasion restriction (Dauthi Voidwalker's release notes).
    if evaded_by_shadow(state, a, b) || evaded_by_flying(state, a, b) {
        return false;
    }
    // Horsemanship (CR 702.31b): can't be blocked except by creatures with
    // horsemanship.
    if kw(a, K::HORSEMANSHIP) && !kw(b, K::HORSEMANSHIP) {
        return false;
    }
    // Skulk (CR 702.118b) and Ring-bearer Tier 1 (CR 701.54c): can't be
    // blocked by creatures with greater power.
    if (kw(a, K::SKULK) || state.is_ring_bearer(attacker))
        && b.characteristics().power.unwrap_or(0) > a.characteristics().power.unwrap_or(0)
    {
        return false;
    }
    // Raging River's piles (a restriction, CR 509.1b): only a creature with
    // flying or one in the pile chosen for this attacker.
    if !state
        .combat
        .pile_limits_allow(attacker, blocker, kw(b, K::FLYING))
    {
        return false;
    }
    // Fear (CR 702.36b): only artifact creatures and/or black creatures.
    if kw(a, K::FEAR) {
        let blocker = b.characteristics();
        if !blocker.types.contains(TypeSet::ARTIFACT) && !blocker.colors.contains(Color::Black) {
            return false;
        }
    }
    // Intimidate (CR 702.13b): any shared color works; colorless is not
    // a color and therefore only an artifact creature can block it.
    if kw(a, K::INTIMIDATE) {
        let blocker = b.characteristics();
        if !blocker.types.contains(TypeSet::ARTIFACT)
            && !blocker.colors.intersects(a.characteristics().colors)
        {
            return false;
        }
    }
    if landwalk_prevents_blocking(state, a, attacked)
        && !crate::static_rules::blocks_despite_landwalk(state, b)
    {
        return false;
    }
    // "Can't block creatures with power equal to or greater than the enchanted
    // creature's toughness" (CR 509.1b).
    if crate::static_rules::too_strong_to_block(state, b, a) {
        return false;
    }
    // Menace is deliberately *not* asked here. CR 702.111b restricts the
    // whole declaration and CR 509.1b is where that is checked, so a
    // function that sees one pair cannot answer it — and asking it here
    // answered "no" every time, because both callers ask before anything is
    // recorded: `progress_step` while it builds the offer, and
    // `declare_blockers` in a per-pair loop that runs to completion before
    // the first `declare_block`. `state.combat.blockers_of(attacker)` was
    // therefore always empty, which made menace read as plain unblockable
    // (#156). The count lives in `Engine::declare_blockers`, and
    // [`menace_satisfiable`] is what keeps the offer from naming a pairing
    // that count must refuse.
    // Unblockable.
    if kw(a, K::UNBLOCKABLE) {
        return false;
    }
    // "Can't block" (CR 509.1b, the restrictions half): read on the
    // **blocker**, where the line above is read on the attacker. The rule
    // covers both in one sentence and they are still two questions — a
    // creature that can't block and a creature that can't be blocked are
    // different cards, and a reader that asked only the attacker answered
    // one of them.
    // Decayed (CR 702.147a): "This creature can't block."
    if kw(b, K::CANT_BLOCK) || kw(b, K::DECAYED) {
        return false;
    }
    // Protection (CR 702.16f): can't be blocked by matching creatures.
    if crate::eval::protected_from(state, attacker, blocker) {
        return false;
    }
    // "Can't be blocked by creatures with power 2 or less" (CR 509.1b):
    // the attacker's restriction, asked of this blocker.
    if state.effects.iter().any(|fx| {
        let (filter, affected, other, source) = match fx.modifier {
            // The Black Gate: a player, bound as its ability resolved.
            baylee_cards_dsl::Modifier::CantBeBlockedByPlayer(player) => {
                return b.controller == player && crate::effects::applies_to(state, fx, a);
            }
            baylee_cards_dsl::Modifier::CantBeBlockedBy(filter) => (filter, a, b, attacker),
            baylee_cards_dsl::Modifier::CantBlock(filter) => (filter, b, a, blocker),
            _ => return false,
        };
        crate::effects::applies_to(state, fx, affected)
            && (!matches!(
                (fx.origin, fx.modifier),
                (
                    crate::effects::EffectOrigin::Resolution,
                    baylee_cards_dsl::Modifier::CantBlock(baylee_cards_dsl::Filter::This),
                )
            ) || other.timestamp < fx.timestamp)
            && crate::eval::matches(
                filter,
                state,
                other,
                fx.controller,
                fx.source.unwrap_or(source),
            )
    }) {
        return false;
    }
    true
}

/// Whether `defending` could field the minimum number of blockers that
/// [`block_bound`] demands (menace's two under CR 702.111b, or more).
///
/// The half of the restriction that *is* answerable one attacker at a time.
/// The restriction itself is on the whole declaration, so [`can_block`] does
/// not try — but a defender with too few creatures that may legally block a
/// bounded attacker has no legal declaration that blocks it at all, and an
/// offer naming that pairing would name a block `declare_blockers` must
/// refuse. The engine publishes only what a player may actually answer.
///
/// The count is over distinct blockers and never over blocks: CR 702.111b
/// asks for two or more *creatures*, so a single creature that may block an
/// additional creature still answers it once. `take(need)` walks
/// `candidates`, which holds each permanent once: [`ready_blockers`], or any
/// list of permanents that includes them (the whole battlefield answers the
/// same, only slower, since [`can_block`] asks the blocker's half again).
///
/// `true` for an attacker without a minimum, so callers may ask it of every
/// attacker without asking twice. The count asked for is the one
/// [`block_bound`] states, so the offer and the declaration read one number.
#[must_use]
pub fn menace_satisfiable(
    state: &GameState,
    defending: PlayerId,
    attacker: ObjectId,
    candidates: &[ObjectId],
) -> bool {
    menace_satisfiable_by(state, defending, attacker, candidates, |_| true)
}

/// The same count, restricted to candidates whose block is affordable.
fn menace_satisfiable_by(
    state: &GameState,
    defending: PlayerId,
    attacker: ObjectId,
    candidates: &[ObjectId],
    mut affordable: impl FnMut(ObjectId) -> bool,
) -> bool {
    if state.object(attacker).is_none() {
        return false;
    }
    let Some(bound) = block_bound(state, attacker) else {
        return true;
    };
    if bound.max_blockers == 0 || bound.min_blockers > bound.max_blockers {
        return false;
    }
    let need = usize::try_from(bound.min_blockers).unwrap_or(usize::MAX);
    candidates
        .iter()
        .copied()
        .filter(|blocker| can_block(state, defending, *blocker, attacker) && affordable(*blocker))
        .take(need)
        .count()
        == need
}

/// How many creatures may block `attacker`, where a rule bounds it: the
/// restriction on the whole declaration that CR 509.1b checks and no pair
/// can answer. Menace is two or more (CR 702.111b), and a minimum-blocker
/// effect can demand more; independent minimums combine by taking the
/// greatest, while independent maximums (`Modifier::MaxBlockers`) combine by
/// taking the lowest. An attacker nobody blocks keeps every such restriction.
///
/// `None` for an attacker any number of creatures may block. The one
/// reader of the rule: the offer states what this returns
/// (`Pending::ChooseBlockers::bounds`), and `Engine::declare_blockers`
/// holds a declaration to it.
#[must_use]
pub fn block_bound(state: &GameState, attacker: ObjectId) -> Option<crate::choice::AttackerBound> {
    let a = state.object(attacker)?;
    let mut minimum = if a.characteristics().keywords.contains(K::MENACE) {
        2
    } else {
        0
    };
    let mut maximum = u32::MAX;
    for effect in state.effects.iter() {
        if !crate::effects::applies_to(state, effect, a) {
            continue;
        }
        match effect.modifier {
            baylee_cards_dsl::Modifier::MinimumBlockers(n) => {
                minimum = minimum.max(u32::from(n));
            }
            baylee_cards_dsl::Modifier::MaxBlockers(n) => {
                maximum = maximum.min(u32::from(n));
            }
            _ => {}
        }
    }
    if let Some(all) = crate::static_rules::blocked_by_all_or_none(state, a) {
        minimum = minimum.max(all);
    }
    (minimum > 1 || maximum < u32::MAX).then_some(crate::choice::AttackerBound {
        attacker,
        min_blockers: minimum,
        max_blockers: maximum,
    })
}

/// The declare-blockers offer for `defending` (CR 509.1a): each creature
/// that may block, and the attackers it may block.
///
/// A minimum-blocker rule restricts the declaration and not the pair, so
/// [`can_block`] cannot answer it — but an attacker this defender could never
/// field enough legal blockers against is one no legal declaration blocks,
/// and offering that pairing would name a block `declare_blockers` has to
/// refuse (#156).
/// Asked once per attacker rather than once per pair, because the answer is
/// the same for every blocker.
///
/// Both walks go over the defender's ready creatures, not the battlefield:
/// the pairs they skip are ones [`can_block`] refuses on the blocker's half
/// alone, and walking the battlefield per attacker made this step cost
/// permanents × attackers ([`ready_blockers`]).
///
/// The one universe the block requirements are measured in: a pair outside
/// it breaks a restriction, and "the maximum possible number of
/// requirements that could be obeyed without disobeying any restrictions"
/// (CR 509.1c) is a maximum over declarations made of these pairs.
#[must_use]
pub fn block_options(
    state: &GameState,
    defending: PlayerId,
    mana_reach: u64,
) -> Vec<crate::choice::BlockOption> {
    block_options_with_reach(
        state,
        defending,
        super::ManaReach {
            primary: mana_reach,
            partner: None,
        },
    )
}

pub(crate) fn block_options_with_reach(
    state: &GameState,
    defending: PlayerId,
    mana_reach: super::ManaReach,
) -> Vec<crate::choice::BlockOption> {
    let mut rules = BlockRules::new(state);
    rules.mana_reach = mana_reach;
    let mut candidates: Vec<ObjectId> = ready_blockers(state, defending);
    rules.prune_ineligible_blockers(&mut candidates);
    loop {
        let blockable: Vec<ObjectId> = state
            .combat
            .attackers()
            .iter()
            .map(|a| a.creature)
            .filter(|attacker| {
                menace_satisfiable_by(state, defending, *attacker, &candidates, |blocker| {
                    rules.allows(blocker, *attacker)
                })
            })
            .collect();
        let mut offered: Vec<crate::choice::BlockOption> = candidates
            .iter()
            .copied()
            .filter_map(|blocker| {
                let attackers: Vec<ObjectId> = blockable
                    .iter()
                    .copied()
                    .filter(|attacker| {
                        can_block(state, defending, blocker, *attacker)
                            && rules.allows(blocker, *attacker)
                    })
                    .collect();
                (!attackers.is_empty()).then_some(crate::choice::BlockOption { blocker, attackers })
            })
            .collect();
        if !rules.has_group_restrictions() {
            return offered;
        }
        let mut active_blockers: Vec<ObjectId> = offered.iter().map(|o| o.blocker).collect();
        let before = active_blockers.len();
        rules.prune_ineligible_blockers(&mut active_blockers);
        if active_blockers.len() == before {
            offered.retain(|o| active_blockers.contains(&o.blocker));
            return offered;
        }
        candidates = active_blockers;
    }
}

/// The rules about the declaration of blockers that effects add to what
/// [`can_block`] asks of one pair: how many attackers a creature may block
/// (CR 509.1a gives it one; "can block an additional creature each
/// combat" raises that), and the requirements (CR 509.1c: "all creatures
/// able to block enchanted creature do so", "it blocks each attacking
/// creature if able").
///
/// Collected once per declaration, for the reason [`AttackRules`] gives.
///
/// # Counting requirements
///
/// A requirement here is always about one pair, a blocker and an attacker:
/// a lure asks each creature able to block its creature to block it, and
/// "blocks each attacking creature" asks its creature to block each
/// attacker. [`BlockRules::demands`] is how many requirements ask for one
/// pair — two lures on one attacker ask twice, and blocking it obeys both —
/// and the requirements a declaration obeys are the sum over its pairs.
///
/// # The maximum
///
/// CR 509.1c refuses a declaration obeying fewer requirements than the
/// most any declaration could obey without breaking a restriction. The
/// restrictions the engine knows are the pairs [`block_options`] offers,
/// each blocker's limit, and each attacker's minimum blockers or none
/// (CR 509.1b). Without a bounded attacker the blockers do not touch one
/// another, and each obeys most by blocking the attackers most requirements
/// ask of it, up to its limit: [`BlockRules::obeying`] does exactly that, so
/// its count is the maximum. A bounded attacker a requirement names ties
/// blockers together — blocking it needs helpers, whose own requirements may
/// then go unobeyed — and there the declaration `obeying` builds is one good
/// declaration and not necessarily the best: its count can fall short of
/// the maximum, and a declaration between the two is accepted. It never
/// refuses a legal declaration, since `obeying`'s own is always one.
///
/// A blocker that costs mana to block with counts for nothing, on either
/// side: "that player is not required to pay that cost, even if blocking
/// with that creature would increase the number of requirements being
/// obeyed" (CR 509.1c). [`BlockRules::demands`] asks nothing of it, so the
/// maximum is the one the other blockers can reach, and blocking with it
/// obeys none of them in their place.
pub struct BlockRules<'a> {
    state: &'a GameState,
    additional: Vec<&'a crate::effects::ContinuousEffect>,
    any_number: Vec<&'a crate::effects::ContinuousEffect>,
    lures: Vec<&'a crate::effects::ContinuousEffect>,
    each: Vec<&'a crate::effects::ContinuousEffect>,
    must_block: Vec<&'a crate::effects::ContinuousEffect>,
    must_be_blocked_at_least: Vec<&'a crate::effects::ContinuousEffect>,
    /// "Must be blocked by a [creature of a kind] if able", with the kind.
    must_be_blocked_by: Vec<(
        &'a crate::effects::ContinuousEffect,
        &'static baylee_cards_dsl::Filter,
    )>,
    co_blockers: Vec<&'a crate::effects::ContinuousEffect>,
    greater_power_blockers: Vec<&'a crate::effects::ContinuousEffect>,
    pairs: Vec<crate::state::MustBlockRequirement>,
    unless_pay_mana: Vec<&'a crate::effects::ContinuousEffect>,
    unless_tap: Vec<&'a crate::effects::ContinuousEffect>,
    unless_more_creatures: Vec<&'a crate::effects::ContinuousEffect>,
    creature_counts: Option<super::CreatureCounts>,
    max_blockers: Option<usize>,
    /// Mana the defending player could still make in the payment window.
    mana_reach: super::ManaReach,
}

impl<'a> BlockRules<'a> {
    /// The rules in force now.
    #[must_use]
    pub fn new(state: &'a GameState) -> Self {
        use baylee_cards_dsl::Modifier;
        let mut rules = Self {
            state,
            additional: Vec::new(),
            any_number: Vec::new(),
            lures: Vec::new(),
            each: Vec::new(),
            must_block: Vec::new(),
            must_be_blocked_at_least: Vec::new(),
            must_be_blocked_by: crate::static_rules::blocked_by_a_kind(state),
            co_blockers: Vec::new(),
            greater_power_blockers: Vec::new(),
            pairs: state
                .per_turn
                .must_block_pairs
                .iter()
                .copied()
                .filter(|req| {
                    state.object(req.blocker.object).is_some_and(|b| {
                        b.zone == crate::zone::Zone::Battlefield && b.version == req.blocker.version
                    }) && state.object(req.attacker.object).is_some_and(|a| {
                        a.zone == crate::zone::Zone::Battlefield
                            && a.version == req.attacker.version
                    })
                })
                .collect(),
            unless_pay_mana: Vec::new(),
            unless_tap: Vec::new(),
            unless_more_creatures: Vec::new(),
            creature_counts: None,
            max_blockers: None,
            mana_reach: super::ManaReach::default(),
        };
        for fx in state.effects.iter() {
            match fx.modifier {
                Modifier::CantBlockUnlessPayMana(_)
                | Modifier::CantBlockUnlessPayManaPerCounter(_)
                | Modifier::CantBlockMatchingUnlessPayMana { .. }
                | Modifier::BlockManaTax { .. } => {
                    rules.unless_pay_mana.push(fx);
                }
                Modifier::CantBlockUnlessYouTap { .. } => {
                    rules.unless_tap.push(fx);
                }
                Modifier::CantBlockUnlessYouControlMoreCreaturesThanAttacker => {
                    rules.unless_more_creatures.push(fx);
                }
                Modifier::CanBlockAdditional(_) => rules.additional.push(fx),
                Modifier::CanBlockAnyNumber => rules.any_number.push(fx),
                Modifier::MustBeBlockedByAllAble | Modifier::MustBeBlockedByAllAbleMatching(_) => {
                    rules.lures.push(fx);
                }
                Modifier::BlocksEachAttackerIfAble => rules.each.push(fx),
                Modifier::MustBlock => rules.must_block.push(fx),
                Modifier::MustBeBlockedByAtLeastIfAble(_) => {
                    rules.must_be_blocked_at_least.push(fx);
                }
                Modifier::CantBlockUnlessCoBlockers { .. } => rules.co_blockers.push(fx),
                Modifier::CantBlockUnlessGreaterPowerBlocks => {
                    rules.greater_power_blockers.push(fx);
                }
                Modifier::MaxBlockersPerCombat(n)
                    if crate::effects::source_is_present(state, fx) =>
                {
                    let cap = usize::from(n);
                    rules.max_blockers = Some(rules.max_blockers.map_or(cap, |cur| cur.min(cap)));
                }
                _ => {}
            }
        }
        rules.creature_counts =
            (!rules.unless_more_creatures.is_empty()).then(|| super::CreatureCounts::new(state));
        rules
    }

    /// Whether any block costs mana, so finding the defender's mana reach is
    /// worth it. Each blocker is offered against the whole reach; the total
    /// cost of several blockers is still checked once, at declaration.
    #[must_use]
    pub fn has_mana_tax(&self) -> bool {
        !self.unless_pay_mana.is_empty()
    }

    /// The same rules with up to `mana` more mana available in the payment
    /// window (CR 509.1d–f).
    #[must_use]
    pub const fn reaching(mut self, mana: u64) -> Self {
        self.mana_reach.primary = mana;
        self
    }

    /// Whether each applicable "unless you control more creatures than the
    /// attacking player" restriction is met for this particular attacker.
    #[must_use]
    pub fn has_required_creature_advantage(&self, blocker: ObjectId, attacker: ObjectId) -> bool {
        if self.unless_more_creatures.is_empty() {
            return true;
        }
        let (Some(blocker_obj), Some(attacker_obj)) =
            (self.state.object(blocker), self.state.object(attacker))
        else {
            return false;
        };
        self.creature_counts.as_ref().is_some_and(|counts| {
            counts.satisfies(
                self.state,
                &self.unless_more_creatures,
                blocker_obj,
                attacker_obj.controller,
            )
        })
    }

    /// Tap-untapped-permanent costs `blocker`'s controller must pay to declare
    /// `blocker` blocking (Hollow Warrior, CR 509.1d).
    #[must_use]
    pub fn tap_tax(
        &self,
        blocker: ObjectId,
    ) -> Vec<(u8, &'static baylee_cards_dsl::Filter, PlayerId, ObjectId)> {
        if self.unless_tap.is_empty() {
            return Vec::new();
        }
        let Some(obj) = self.state.object(blocker) else {
            return Vec::new();
        };
        self.unless_tap
            .iter()
            .filter_map(|fx| {
                let baylee_cards_dsl::Modifier::CantBlockUnlessYouTap { count, filter } =
                    fx.modifier
                else {
                    return None;
                };
                crate::effects::applies_to(self.state, fx, obj).then_some((
                    count,
                    filter,
                    fx.controller,
                    fx.source.unwrap_or(blocker),
                ))
            })
            .collect()
    }

    /// Whether declaring `blocker` requires tapping another permanent.
    #[must_use]
    pub fn has_tap_tax(&self, blocker: ObjectId) -> bool {
        !self.tap_tax(blocker).is_empty()
    }

    /// Whether `blocker`'s controller controls enough other untapped permanents
    /// to pay `blocker`'s tap-to-block restrictions individually.
    #[must_use]
    pub fn can_pay_tap_tax(&self, blocker: ObjectId) -> bool {
        let taxes = self.tap_tax(blocker);
        if taxes.is_empty() {
            return true;
        }
        let Some(obj) = self.state.object(blocker) else {
            return false;
        };
        for (count, filter, you, source) in taxes {
            let have = self
                .state
                .battlefield_seen()
                .filter(|&id| {
                    id != blocker
                        && self.state.object(id).is_some_and(|p| {
                            p.controller == obj.controller
                                && !p.status.contains(Status::TAPPED)
                                && crate::eval::matches(filter, self.state, p, you, source)
                        })
                })
                .count();
            if have < usize::from(count) {
                return false;
            }
        }
        true
    }

    /// Whether every non-mana restriction permits this exact declaration.
    /// Mana stays separate because its payment window may make it payable.
    #[must_use]
    pub fn can_declare(&self, defending: PlayerId, blocker: ObjectId, attacker: ObjectId) -> bool {
        can_block(self.state, defending, blocker, attacker)
            && self.has_required_creature_advantage(blocker, attacker)
            && self.can_pay_tap_tax(blocker)
    }

    /// All restrictions this offer can answer for one pair. Mana is included
    /// here but not in the declaration's first pass, whose payment window
    /// may still make the cost payable.
    fn allows(&self, blocker: ObjectId, attacker: ObjectId) -> bool {
        self.has_required_creature_advantage(blocker, attacker)
            && self.can_pay_tap_tax(blocker)
            && self.can_pay_mana(blocker, attacker)
    }

    /// Whether this block's tax can be paid from its controller's pool or
    /// the sources the payment window offers.
    #[must_use]
    fn can_pay_mana(&self, blocker: ObjectId, attacker: ObjectId) -> bool {
        let tax = self.mana_tax(blocker, attacker);
        if tax == 0 {
            return true;
        }
        let Some(object) = self.state.object(blocker) else {
            return false;
        };
        let pool = &self.state.players[usize::from(object.controller.get())].mana_pool;
        crate::mana_pay::can_pay(
            pool,
            &baylee_core::mana::ManaCost::ZERO.with_more_generic(tax),
        ) || pool
            .total()
            .saturating_add(self.mana_reach.of(object.controller))
            >= u64::from(tax)
    }

    /// Maximum number of creatures that may block this combat, if capped.
    #[must_use]
    pub const fn max_blockers(&self) -> Option<usize> {
        self.max_blockers
    }

    /// Whether any block requirement is in force. Without one, every
    /// declaration obeys the most that can be obeyed, which is none.
    /// Whether any co-blocker group restriction (`CR 509.1b`) is in force.
    #[must_use]
    pub fn has_group_restrictions(&self) -> bool {
        !self.co_blockers.is_empty() || !self.greater_power_blockers.is_empty()
    }

    /// Whether `blocker`'s co-blocker and greater-power restrictions (`CR 509.1b`)
    /// are satisfied by the distinct blocker set `group`.
    #[must_use]
    pub fn satisfies_blocker_group_for(&self, blocker: ObjectId, group: &[ObjectId]) -> bool {
        if !self.has_group_restrictions() {
            return true;
        }
        let Some(obj) = self.state.object(blocker) else {
            return false;
        };
        for fx in &self.co_blockers {
            let baylee_cards_dsl::Modifier::CantBlockUnlessCoBlockers { min_others, filter } =
                fx.modifier
            else {
                continue;
            };
            if !crate::effects::applies_to(self.state, fx, obj) {
                continue;
            }
            let count = group
                .iter()
                .copied()
                .filter(|&other_id| {
                    other_id != blocker
                        && self.state.object(other_id).is_some_and(|other| {
                            crate::eval::matches(
                                filter,
                                self.state,
                                other,
                                fx.controller,
                                fx.source.unwrap_or(blocker),
                            )
                        })
                })
                .count();
            if count < usize::from(min_others) {
                return false;
            }
        }
        for fx in &self.greater_power_blockers {
            if !crate::effects::applies_to(self.state, fx, obj) {
                continue;
            }
            let my_power = obj.characteristics().power.unwrap_or(0);
            let has_greater = group.iter().copied().any(|other_id| {
                other_id != blocker
                    && self
                        .state
                        .object(other_id)
                        .is_some_and(|other| other.characteristics().power.unwrap_or(0) > my_power)
            });
            if !has_greater {
                return false;
            }
        }
        true
    }

    /// Whether every blocker in `group` satisfies all active co-blocker
    /// restrictions (`CR 509.1b`).
    #[must_use]
    pub fn satisfies_blocker_group(&self, group: &[ObjectId]) -> bool {
        !self.has_group_restrictions()
            || group
                .iter()
                .all(|&blocker| self.satisfies_blocker_group_for(blocker, group))
    }

    /// Fixed-point pruning removing candidate blockers whose co-blocker or
    /// greater-power restrictions cannot be met (`CR 509.1b`).
    pub fn prune_ineligible_blockers(&self, candidates: &mut Vec<ObjectId>) {
        if !self.has_group_restrictions() {
            return;
        }
        let max_cap = self.max_blockers.unwrap_or(usize::MAX);
        let existing: Vec<ObjectId> = self
            .state
            .combat
            .blockers
            .iter()
            .map(|b| b.blocker)
            .collect();
        loop {
            let before = candidates.len();
            let mut full_pool = existing.clone();
            for &c in candidates.iter() {
                if !full_pool.contains(&c) {
                    full_pool.push(c);
                }
            }
            candidates.retain(|&id| {
                let Some(obj) = self.state.object(id) else {
                    return false;
                };
                let min_group = self
                    .co_blockers
                    .iter()
                    .filter(|fx| crate::effects::applies_to(self.state, fx, obj))
                    .filter_map(|fx| match fx.modifier {
                        baylee_cards_dsl::Modifier::CantBlockUnlessCoBlockers {
                            min_others,
                            ..
                        } => Some(usize::from(min_others).saturating_add(1)),
                        _ => None,
                    })
                    .chain(
                        self.greater_power_blockers
                            .iter()
                            .filter(|fx| crate::effects::applies_to(self.state, fx, obj))
                            .map(|_| 2_usize),
                    )
                    .max()
                    .unwrap_or(1);
                min_group <= max_cap && self.satisfies_blocker_group_for(id, &full_pool)
            });
            if candidates.len() == before {
                break;
            }
        }
    }

    /// Whether any block requirement is in force (`CR 509.1c`).
    #[must_use]
    pub fn has_requirements(&self) -> bool {
        !self.lures.is_empty()
            || !self.each.is_empty()
            || !self.must_block.is_empty()
            || !self.must_be_blocked_at_least.is_empty()
            || !self.must_be_blocked_by.is_empty()
            || !self.pairs.is_empty()
    }

    /// How many of the requirements "must be blocked by a [kind]" on `attacker`
    /// a block by `blocker` obeys that none of `declared` obeys yet. Each is one
    /// requirement, whoever and however many obey it (CR 509.1c).
    fn wanted_kinds(
        &self,
        blocker: ObjectId,
        attacker: ObjectId,
        declared: &[(ObjectId, ObjectId)],
    ) -> usize {
        self.must_be_blocked_by
            .iter()
            .filter(|&&wanted| {
                crate::static_rules::is_the_wanted_blocker(self.state, wanted, blocker, attacker)
                    && !declared.iter().any(|&(other, blocked)| {
                        blocked == attacker
                            && self.blocks_for_free(other, blocked)
                            && crate::static_rules::is_the_wanted_blocker(
                                self.state, wanted, other, attacker,
                            )
                    })
            })
            .count()
    }

    /// Whether declaring this block costs nothing, which is what a requirement
    /// may ask for (CR 509.1c).
    fn blocks_for_free(&self, blocker: ObjectId, attacker: ObjectId) -> bool {
        self.mana_tax(blocker, attacker) == 0 && !self.has_tap_tax(blocker)
    }

    fn attacker_at_least_thresholds(&self, attacker: ObjectId) -> Vec<usize> {
        if self.must_be_blocked_at_least.is_empty() {
            return Vec::new();
        }
        let Some(obj) = self.state.object(attacker) else {
            return Vec::new();
        };
        self.must_be_blocked_at_least
            .iter()
            .filter(|fx| crate::effects::applies_to(self.state, fx, obj))
            .filter_map(|fx| match fx.modifier {
                baylee_cards_dsl::Modifier::MustBeBlockedByAtLeastIfAble(n) if n > 0 => {
                    Some(usize::from(n))
                }
                _ => None,
            })
            .collect()
    }

    fn satisfiable_at_least_count(&self, blocker: ObjectId, attacker: ObjectId) -> usize {
        let thresholds = self.attacker_at_least_thresholds(attacker);
        if thresholds.is_empty() {
            return 0;
        }
        let max_bound = block_bound(self.state, attacker).map_or(usize::MAX, |b| {
            usize::try_from(b.max_blockers).unwrap_or(usize::MAX)
        });
        let min_bound = block_bound(self.state, attacker)
            .map_or(0, |b| usize::try_from(b.min_blockers).unwrap_or(usize::MAX));
        if min_bound > max_bound {
            return 0;
        }
        let cap = self.max_blockers.unwrap_or(usize::MAX).min(max_bound);
        let max_need = thresholds.iter().copied().max().unwrap_or(0).max(min_bound);
        let untaxed_able = if max_need <= 1 {
            usize::from(cap >= 1)
        } else {
            let Some(defending) = self.state.object(blocker).map(|o| o.controller) else {
                return 0;
            };
            let mut pool = ready_blockers(self.state, defending);
            self.prune_ineligible_blockers(&mut pool);
            pool.into_iter()
                .filter(|&b| {
                    can_block(self.state, defending, b, attacker)
                        && self.allows(b, attacker)
                        && self.mana_tax(b, attacker) == 0
                        && !self.has_tap_tax(b)
                })
                .count()
                .min(cap)
        };
        if min_bound > 1 && untaxed_able < min_bound {
            return 0;
        }
        thresholds
            .into_iter()
            .filter(|&need| untaxed_able >= need)
            .count()
    }

    /// Total generic mana cost `blocker`'s controller must pay to declare it
    /// blocking `attacker` (CR 509.1d–f).
    #[must_use]
    pub fn mana_tax(&self, blocker: ObjectId, attacker: ObjectId) -> u32 {
        let (Some(obj), Some(attacker_obj)) =
            (self.state.object(blocker), self.state.object(attacker))
        else {
            return 0;
        };
        self.unless_pay_mana
            .iter()
            .filter_map(|fx| {
                let amount = match fx.modifier {
                    baylee_cards_dsl::Modifier::CantBlockUnlessPayMana(n) => n,
                    baylee_cards_dsl::Modifier::CantBlockUnlessPayManaPerCounter(kind) => {
                        u32::from(obj.counters.get(kind))
                    }
                    baylee_cards_dsl::Modifier::CantBlockMatchingUnlessPayMana {
                        attacker: filter,
                        mana,
                    } => {
                        if !crate::eval::matches(
                            filter,
                            self.state,
                            attacker_obj,
                            fx.controller,
                            fx.source.unwrap_or(blocker),
                        ) {
                            return None;
                        }
                        mana
                    }
                    baylee_cards_dsl::Modifier::BlockManaTax { amount } => {
                        if matches!(amount, baylee_cards_dsl::Amount::TotalCountersOnSubject) {
                            obj.counters
                                .iter()
                                .map(|(_, n)| u32::from(n))
                                .fold(0_u32, u32::saturating_add)
                        } else {
                            crate::eval::amount(
                                &amount,
                                self.state,
                                fx.controller,
                                fx.source.unwrap_or(blocker),
                                None,
                            )
                        }
                    }
                    _ => return None,
                };
                crate::effects::applies_to(self.state, fx, obj).then_some(amount)
            })
            .fold(0_u32, u32::saturating_add)
    }

    /// How many attackers `blocker` may block (CR 509.1a): one, one more
    /// for each "additional creature", and `None` for any number.
    #[must_use]
    pub fn capacity(&self, blocker: ObjectId) -> Option<usize> {
        let state = self.state;
        let Some(obj) = state.object(blocker) else {
            return Some(1);
        };
        if self
            .any_number
            .iter()
            .any(|fx| crate::effects::applies_to(state, fx, obj))
        {
            return None;
        }
        let more: usize = self
            .additional
            .iter()
            .filter(|fx| crate::effects::applies_to(state, fx, obj))
            .map(|fx| match fx.modifier {
                baylee_cards_dsl::Modifier::CanBlockAdditional(n) => usize::from(n),
                _ => 0,
            })
            .sum();
        Some(1 + more)
    }

    /// How many requirements ask `blocker` to block `attacker`: each lure
    /// on the attacker and each "blocks each attacking creature" on the
    /// blocker. Asked only of a pair [`block_options`] offers, which is
    /// what "able to block" means.
    ///
    /// None for a blocker that can't block unless its controller pays a cost
    /// (Myr Prototype): "that player is not required to pay that cost, even
    /// if blocking with that creature would increase the number of
    /// requirements being obeyed" (CR 509.1c). Such a blocker is still
    /// offered, and may be declared and paid for, but the declaration is
    /// held to the requirements of the others alone, as an attack is
    /// (`attack_question`, CR 508.1d).
    fn must_block_count(&self, blocker: ObjectId) -> usize {
        if self.must_block.is_empty() {
            return 0;
        }
        self.state.object(blocker).map_or(0, |obj| {
            self.must_block
                .iter()
                .filter(|fx| crate::effects::applies_to(self.state, fx, obj))
                .count()
        })
    }

    fn pair_demands(&self, blocker: ObjectId, attacker: ObjectId) -> usize {
        if self.mana_tax(blocker, attacker) > 0 || self.has_tap_tax(blocker) {
            return 0;
        }
        let state = self.state;
        let on = |effects: &[&crate::effects::ContinuousEffect], id: ObjectId| {
            state.object(id).map_or(0, |obj| {
                effects
                    .iter()
                    .filter(|fx| crate::effects::applies_to(state, fx, obj))
                    // Marble Priest's lure binds only the blockers its
                    // filter names (Walls), read with the effect's
                    // controller as "you".
                    .filter(|fx| match fx.modifier {
                        baylee_cards_dsl::Modifier::MustBeBlockedByAllAbleMatching(filter) => {
                            state.object(blocker).is_some_and(|b| {
                                crate::eval::matches(
                                    filter,
                                    state,
                                    b,
                                    fx.controller,
                                    fx.source.unwrap_or(attacker),
                                )
                            })
                        }
                        _ => true,
                    })
                    .count()
            })
        };
        let pair_demands = self
            .pairs
            .iter()
            .filter(|req| req.blocker.object == blocker && req.attacker.object == attacker)
            .count();
        on(&self.lures, attacker) + on(&self.each, blocker) + pair_demands
    }

    /// Minimum number of mandatory blocks demanded for `(blocker, attacker)`.
    #[must_use]
    pub fn demands(&self, blocker: ObjectId, attacker: ObjectId) -> usize {
        if self.mana_tax(blocker, attacker) > 0 || self.has_tap_tax(blocker) {
            return 0;
        }
        self.pair_demands(blocker, attacker)
            + self.must_block_count(blocker)
            + self.satisfiable_at_least_count(blocker, attacker)
            + self.wanted_kinds(blocker, attacker, &[])
    }

    /// How many requirements `declared` obeys. Each pair counts once, so a
    /// declaration naming a pair twice is refused before it is counted.
    #[must_use]
    pub fn obeyed(&self, declared: &[(ObjectId, ObjectId)]) -> usize {
        if !self.has_requirements() {
            return 0;
        }
        let pair_total: usize = declared
            .iter()
            .map(|(b, a)| self.pair_demands(*b, *a))
            .sum();
        let mut blocker_total = 0_usize;
        if !self.must_block.is_empty() {
            let mut counted = std::collections::BTreeSet::new();
            for &(b, a) in declared {
                if self.mana_tax(b, a) == 0 && !self.has_tap_tax(b) && counted.insert(b) {
                    blocker_total += self.must_block_count(b);
                }
            }
        }
        let mut at_least_total = 0_usize;
        if !self.must_be_blocked_at_least.is_empty() {
            for attacker in self.state.combat.attackers() {
                let thresholds = self.attacker_at_least_thresholds(attacker.creature);
                if thresholds.is_empty() {
                    continue;
                }
                let untaxed_on = declared
                    .iter()
                    .filter(|&&(b, a)| {
                        a == attacker.creature && self.mana_tax(b, a) == 0 && !self.has_tap_tax(b)
                    })
                    .count();
                at_least_total += thresholds
                    .into_iter()
                    .filter(|&need| untaxed_on >= need)
                    .count();
            }
        }
        let mut kinds_total = 0_usize;
        if !self.must_be_blocked_by.is_empty() {
            for (index, &(blocker, attacker)) in declared.iter().enumerate() {
                if self.blocks_for_free(blocker, attacker) {
                    kinds_total += self.wanted_kinds(blocker, attacker, &declared[..index]);
                }
            }
        }
        pair_total + blocker_total + at_least_total + kinds_total
    }

    /// One legal declaration out of `options` that obeys as many
    /// requirements as the engine holds a declaration to (the header's
    /// "The maximum"): empty when none is in force.
    ///
    /// Each blocker takes the attackers most requirements ask of it, up to
    /// its limit — attackers without a minimum-blocker restriction first,
    /// since blocking one needs nobody else, and within each kind the most
    /// asked first. A bounded attacker with too few blockers then gets
    /// helpers from any creatures that may block it and have room, or loses
    /// the incomplete block (CR 509.1b, 702.111b). Every pair is one
    /// `options` offers, and no blocker exceeds its limit, so
    /// `declare_blockers` accepts it.
    #[must_use]
    #[allow(clippy::too_many_lines)]
    pub fn obeying(&self, options: &[crate::choice::BlockOption]) -> Vec<(ObjectId, ObjectId)> {
        if !self.has_requirements() {
            return Vec::new();
        }
        let minimum = |attacker: ObjectId| {
            block_bound(self.state, attacker).map_or(0, |bound| {
                usize::try_from(bound.min_blockers).unwrap_or(usize::MAX)
            })
        };
        let maximum = |attacker: ObjectId| {
            block_bound(self.state, attacker).map_or(usize::MAX, |bound| {
                usize::try_from(bound.max_blockers).unwrap_or(usize::MAX)
            })
        };
        let room = |blocker: ObjectId| self.capacity(blocker).unwrap_or(usize::MAX);
        let mut distinct_blockers: std::collections::BTreeSet<ObjectId> = self
            .state
            .combat
            .blockers
            .iter()
            .map(|b| b.blocker)
            .collect();
        let can_add_blocker =
            |set: &std::collections::BTreeSet<ObjectId>, b: ObjectId| match self.max_blockers {
                Some(max) => set.contains(&b) || set.len() < max,
                None => true,
            };
        let mut chosen: Vec<(ObjectId, ObjectId)> = Vec::new();
        for option in options {
            if !can_add_blocker(&distinct_blockers, option.blocker) {
                continue;
            }
            let mut asked: Vec<(bool, std::cmp::Reverse<usize>, ObjectId)> = option
                .attackers
                .iter()
                .filter_map(|attacker| {
                    let min = minimum(*attacker);
                    let max = maximum(*attacker);
                    let current = chosen.iter().filter(|(_, a)| *a == *attacker).count();
                    let at_least_thresholds = self.attacker_at_least_thresholds(*attacker);
                    let max_at_least = at_least_thresholds.iter().copied().max().unwrap_or(0);
                    let unsatisfied_at_least = if self.mana_tax(option.blocker, *attacker) == 0
                        && !self.has_tap_tax(option.blocker)
                    {
                        self.satisfiable_at_least_count(option.blocker, *attacker)
                            .min(
                                at_least_thresholds
                                    .into_iter()
                                    .filter(|&need| current < need)
                                    .count(),
                            )
                    } else {
                        0
                    };
                    let unmet_kinds = if self.must_be_blocked_by.is_empty()
                        || !self.blocks_for_free(option.blocker, *attacker)
                    {
                        0
                    } else {
                        self.wanted_kinds(option.blocker, *attacker, &chosen)
                    };
                    let demands = self.pair_demands(option.blocker, *attacker)
                        + self.must_block_count(option.blocker)
                        + unsatisfied_at_least
                        + unmet_kinds;
                    (demands > 0 && min <= max && current < max).then_some((
                        min.max(max_at_least) > 1,
                        std::cmp::Reverse(demands),
                        *attacker,
                    ))
                })
                .collect();
            asked.sort_by_key(|(bounded, demands, _)| (*bounded, *demands));
            let before = chosen.len();
            let capacity = room(option.blocker);
            let mut taken = 0_usize;
            for (_, _, attacker) in asked {
                if taken >= capacity {
                    break;
                }
                let current = chosen.iter().filter(|(_, a)| *a == attacker).count();
                let at_least_gain = self
                    .attacker_at_least_thresholds(attacker)
                    .into_iter()
                    .filter(|&need| current < need)
                    .count();
                if taken > 0
                    && self.pair_demands(option.blocker, attacker)
                        + at_least_gain
                        + self.wanted_kinds(option.blocker, attacker, &chosen)
                        == 0
                {
                    continue;
                }
                chosen.push((option.blocker, attacker));
                taken += 1;
            }
            if chosen.len() > before {
                distinct_blockers.insert(option.blocker);
            }
        }
        let needed_for = |attacker: ObjectId| {
            let max_req = self
                .attacker_at_least_thresholds(attacker)
                .into_iter()
                .filter(|&need| need <= maximum(attacker))
                .max()
                .unwrap_or(0);
            minimum(attacker).max(max_req)
        };
        let bounded: Vec<ObjectId> = chosen
            .iter()
            .map(|(_, attacker)| *attacker)
            .filter(|attacker| needed_for(*attacker) > 1)
            .collect();
        for attacker in bounded {
            let need = needed_for(attacker);
            let cap = maximum(attacker);
            if need > cap {
                chosen.retain(|(_, a)| *a != attacker);
                continue;
            }
            let mut count = chosen.iter().filter(|(_, a)| *a == attacker).count();
            while count > 0 && count < need {
                // Never a blocker that costs mana: `obeying` is a declaration
                // nobody has to pay for (CR 509.1c), and the clock answers with it.
                let helper = options.iter().find(|o| {
                    self.mana_tax(o.blocker, attacker) == 0
                        && can_add_blocker(&distinct_blockers, o.blocker)
                        && o.attackers.contains(&attacker)
                        && !chosen
                            .iter()
                            .any(|(b, a)| *b == o.blocker && *a == attacker)
                        && chosen.iter().filter(|(b, _)| *b == o.blocker).count() < room(o.blocker)
                });
                if let Some(helper) = helper {
                    distinct_blockers.insert(helper.blocker);
                    chosen.push((helper.blocker, attacker));
                    count += 1;
                } else {
                    if minimum(attacker) > 1 {
                        chosen.retain(|(_, a)| *a != attacker);
                    }
                    break;
                }
            }
        }
        if self.has_group_restrictions() && !chosen.is_empty() {
            let mut group: Vec<ObjectId> = distinct_blockers.iter().copied().collect();
            if !self.satisfies_blocker_group(&group) {
                for option in options {
                    if distinct_blockers.contains(&option.blocker)
                        || !can_add_blocker(&distinct_blockers, option.blocker)
                    {
                        continue;
                    }
                    if let Some(&att) = option.attackers.iter().find(|&&a| {
                        self.mana_tax(option.blocker, a) == 0
                            && !self.has_tap_tax(option.blocker)
                            && chosen.iter().filter(|(_, x)| *x == a).count() < maximum(a)
                            && minimum(a) <= 1
                    }) {
                        distinct_blockers.insert(option.blocker);
                        chosen.push((option.blocker, att));
                        group.push(option.blocker);
                        if self.satisfies_blocker_group(&group) {
                            break;
                        }
                    }
                }
                if !self.satisfies_blocker_group(&group) {
                    chosen.clear();
                }
            }
        }
        self.refine_obeying(options, chosen)
    }

    /// Refines `greedy` only when a strictly higher CR 509.1c requirement count
    /// is reachable under `max_blockers`, per-blocker capacity, and minimum
    /// blocker bounds (such as menace or `MaxBlockersPerCombat` with competing
    /// pair/lure demands). Preserves `greedy` byte-for-byte whenever its score
    /// is already optimal.
    fn refine_obeying(
        &self,
        options: &[crate::choice::BlockOption],
        greedy: Vec<(ObjectId, ObjectId)>,
    ) -> Vec<(ObjectId, ObjectId)> {
        let mut best_score = self.obeyed(&greedy);
        let relevant_attackers: std::collections::BTreeSet<ObjectId> = options
            .iter()
            .flat_map(|o| {
                o.attackers
                    .iter()
                    .copied()
                    .filter(|&a| self.demands(o.blocker, a) > 0)
            })
            .collect();
        if relevant_attackers.is_empty() {
            return greedy;
        }
        let relevant_ref = &relevant_attackers;
        let include_all = self.has_group_restrictions();
        let edges: Vec<(ObjectId, ObjectId, usize, usize)> = options
            .iter()
            .flat_map(|o| {
                let blocker = o.blocker;
                o.attackers
                    .iter()
                    .copied()
                    .filter(move |&a| {
                        (include_all || relevant_ref.contains(&a))
                            && self.mana_tax(blocker, a) == 0
                            && !self.has_tap_tax(blocker)
                    })
                    .map(move |a| {
                        (
                            blocker,
                            a,
                            self.pair_demands(blocker, a),
                            self.demands(blocker, a),
                        )
                    })
            })
            .collect();
        if edges.len() > 18 {
            return greedy;
        }
        let mut suffix_upper = vec![0_usize; edges.len() + 1];
        for i in (0..edges.len()).rev() {
            suffix_upper[i] = suffix_upper[i + 1] + edges[i].3;
        }
        if suffix_upper[0] <= best_score {
            return greedy;
        }
        let base_distinct: std::collections::BTreeSet<ObjectId> = self
            .state
            .combat
            .blockers
            .iter()
            .map(|b| b.blocker)
            .collect();
        let minimum = |attacker: ObjectId| {
            block_bound(self.state, attacker).map_or(0, |bound| {
                usize::try_from(bound.min_blockers).unwrap_or(usize::MAX)
            })
        };
        let maximum = |attacker: ObjectId| {
            block_bound(self.state, attacker).map_or(usize::MAX, |bound| {
                usize::try_from(bound.max_blockers).unwrap_or(usize::MAX)
            })
        };
        let room = |blocker: ObjectId| self.capacity(blocker).unwrap_or(usize::MAX);
        let mut best = greedy;
        let mut current: Vec<(ObjectId, ObjectId)> = Vec::new();
        let mut ctx = ObeySearch {
            rules: self,
            edges: &edges,
            suffix_upper: &suffix_upper,
            base_distinct: &base_distinct,
            best_score: &mut best_score,
            best: &mut best,
        };
        obey_dfs(0, 0, &mut current, &mut ctx, &minimum, &maximum, &room);
        best
    }
}

struct ObeySearch<'b, 'a> {
    rules: &'b BlockRules<'a>,
    edges: &'b [(ObjectId, ObjectId, usize, usize)],
    suffix_upper: &'b [usize],
    base_distinct: &'b std::collections::BTreeSet<ObjectId>,
    best_score: &'b mut usize,
    best: &'b mut Vec<(ObjectId, ObjectId)>,
}

fn obey_dfs(
    idx: usize,
    score: usize,
    current: &mut Vec<(ObjectId, ObjectId)>,
    ctx: &mut ObeySearch<'_, '_>,
    minimum: &dyn Fn(ObjectId) -> usize,
    maximum: &dyn Fn(ObjectId) -> usize,
    room: &dyn Fn(ObjectId) -> usize,
) {
    if score + ctx.suffix_upper[idx] <= *ctx.best_score {
        return;
    }
    if idx == ctx.edges.len() {
        for &(_, attacker, _, _) in ctx.edges {
            let count = current.iter().filter(|(_, a)| *a == attacker).count();
            if count > 0 && (count < minimum(attacker) || count > maximum(attacker)) {
                return;
            }
        }
        if ctx.rules.has_group_restrictions() {
            let mut set = ctx.base_distinct.clone();
            for &(b, _) in current.iter() {
                set.insert(b);
            }
            let group: Vec<ObjectId> = set.into_iter().collect();
            if !ctx.rules.satisfies_blocker_group(&group) {
                return;
            }
        }
        let final_score = if ctx.rules.must_be_blocked_at_least.is_empty()
            && ctx.rules.must_be_blocked_by.is_empty()
        {
            score
        } else {
            ctx.rules.obeyed(current)
        };
        if final_score > *ctx.best_score {
            *ctx.best_score = final_score;
            ctx.best.clone_from(current);
        }
        return;
    }
    let (blocker, attacker, pair_demand, _) = ctx.edges[idx];
    let used_by_blocker = current.iter().filter(|(b, _)| *b == blocker).count();
    let on_attacker = current.iter().filter(|(_, a)| *a == attacker).count();
    let distinct_ok = match ctx.rules.max_blockers {
        None => true,
        Some(max) => {
            ctx.base_distinct.contains(&blocker) || used_by_blocker > 0 || {
                let mut set = ctx.base_distinct.clone();
                for &(b, _) in current.iter() {
                    set.insert(b);
                }
                set.len() < max
            }
        }
    };
    if distinct_ok
        && used_by_blocker < room(blocker)
        && minimum(attacker) <= maximum(attacker)
        && on_attacker < maximum(attacker)
    {
        let first_block_bonus = if used_by_blocker == 0 {
            ctx.rules.must_block_count(blocker)
        } else {
            0
        };
        let at_least_upper = ctx.rules.satisfiable_at_least_count(blocker, attacker)
            + ctx.rules.wanted_kinds(blocker, attacker, &[]);
        current.push((blocker, attacker));
        obey_dfs(
            idx + 1,
            score + pair_demand + first_block_bonus + at_least_upper,
            current,
            ctx,
            minimum,
            maximum,
            room,
        );
        current.pop();
    }
    obey_dfs(idx + 1, score, current, ctx, minimum, maximum, room);
}

impl GameState {
    pub(crate) fn blocked_only_by(&self, attacker: ObjectId, blocker: ObjectId) -> bool {
        self.source_identity(attacker)
            .zip(self.source_identity(blocker))
            .is_some_and(|(attacker, blocker)| self.combat.blocked_only_by(attacker, blocker))
    }

    /// Records a block pair and the first blocked transition separately.
    pub(crate) fn declare_block(&mut self, blocker: ObjectId, attacker: ObjectId) {
        let became_blocked = !self.combat.is_blocked(attacker);
        let (Some(blocker_ref), Some(attacker_ref)) = (
            self.source_identity(blocker),
            self.source_identity(attacker),
        ) else {
            return;
        };
        self.combat.declare_block(blocker_ref, attacker_ref);
        self.record_blocked_or_blocking(blocker_ref, attacker_ref);
        if let Some(controller) = self.object(attacker).map(|o| o.controller) {
            self.per_turn.blocks.push(crate::state::BlockRecord {
                blocker: blocker_ref,
                attacker: attacker_ref,
                attacker_controller: controller,
            });
        }
        self.journal.record(crate::event::GameEvent::BecameBlocker {
            object: blocker,
            attacker,
        });
        if became_blocked {
            self.journal
                .record(crate::event::GameEvent::AttackerBlocked { object: attacker });
        }
    }
}
