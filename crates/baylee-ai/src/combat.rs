//! What to attack with, and what to block.
//!
//! Both halves of combat are the same question asked twice — *if these two
//! creatures meet, who dies?* — so they share one function for it and one
//! for the keywords that change the answer. Before this existed the agent
//! swung with its whole board every turn and blocked with nothing, ever:
//! `Pending::ChooseBlockers` was answered `blockers: vec![]` for the life
//! of the project, and the acceptance soak could not see it because it
//! counted finished games and not what was played.
//!
//! Everything here reads a [`PlayerView`] and the offered choice, so the
//! agent still cannot see a card it is not entitled to. Which creature may
//! block which attacker is *not* decided here either: evasion is a pairing
//! question (CR 509.1a) and the engine answers it in
//! [`BlockOption::attackers`].

use crate::board::Board;
use baylee_cards_dsl::KeywordSet;
use baylee_core::ids::{Defender, ObjectId, PlayerId};
use baylee_core::types::TypeSet;
use baylee_engine::choice::{AttackerBound, BlockOption};
use baylee_view::{ObjectStatus, PlayerView, PublicObject};
use std::collections::BTreeSet;

/// A creature, reduced to what a combat exchange depends on.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Fighter {
    pub power: i32,
    /// Toughness *left*: damage already marked comes off it, because a
    /// 4/4 with 3 damage on it dies to a 1/1.
    pub toughness: i32,
    pub keywords: u128,
    /// Mana value, the only measure of worth available from a view — a
    /// trade is judged by it, and it is a poor judge that is nonetheless
    /// the same one for both sides.
    pub worth: u32,
    /// Whether a creature that blocks it is sacrificed at the end of combat,
    /// as the Ring-bearer's blockers are from the third time the Ring tempts
    /// its controller (CR 701.54c): lost whatever the damage does.
    pub eats_blockers: bool,
}

impl Fighter {
    /// `None` for an object whose power or toughness the view does not say.
    /// Found by handle through a [`Board`], never by `PlayerView::object`,
    /// whose walk over every zone made a combat decision quadratic in the
    /// creatures on the table.
    pub(crate) fn from_object(o: &PublicObject) -> Option<Self> {
        Some(Self {
            power: i32::from(o.power?),
            toughness: i32::from(o.toughness?) - i32::from(o.damage),
            keywords: o.keywords,
            worth: o.mana_value,
            eats_blockers: false,
        })
    }

    /// [`Self::from_object`] with what the Ring gives its bearer in combat
    /// (CR 701.54c), which stands on the controller's seat and not on the
    /// creature: a creature with greater power can't block it, which is
    /// skulk, and from the third ability on its blockers are lost.
    ///
    /// `ring` says whether the profile reads it at all
    /// ([`AIProfile::RING_BEARER`](crate::AIProfile::RING_BEARER)).
    pub(crate) fn in_view(view: &PlayerView, ring: bool, o: &PublicObject) -> Option<Self> {
        let mut fighter = Self::from_object(o)?;
        if ring && let Some(seat) = view.seat_of_ring_bearer(o.id) {
            fighter.keywords |= KeywordSet::SKULK.bits();
            fighter.eats_blockers = seat.ring_level() >= 3;
        }
        Some(fighter)
    }

    pub(crate) fn has(self, k: KeywordSet) -> bool {
        self.keywords & k.bits() != 0
    }

    /// Whether this creature's damage is lethal to `other` (CR 704.5g).
    fn kills(self, other: Self) -> bool {
        if other.has(KeywordSet::INDESTRUCTIBLE) {
            return false;
        }
        // Deathtouch: any nonzero amount is lethal (CR 702.2b).
        if self.has(KeywordSet::DEATHTOUCH) && self.power > 0 {
            return true;
        }
        self.power >= other.toughness && self.power > 0
    }

    fn strikes_first(self) -> bool {
        self.has(KeywordSet::FIRST_STRIKE) || self.has(KeywordSet::DOUBLE_STRIKE)
    }
}

/// What happens when `attacker` and `blocker` meet alone.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Exchange {
    pub attacker_dies: bool,
    pub blocker_dies: bool,
}

/// One attacker against one blocker, first strike included.
///
/// First strike is the reason this is a function and not two comparisons:
/// when exactly one side has it *and* kills with it, the other never deals
/// its damage at all, which turns what looks like a trade into a free kill
/// in one direction and a wasted creature in the other. Double strike is
/// treated as first strike here — a creature that kills in the first step
/// does not need the second.
pub(crate) fn exchange(attacker: Fighter, blocker: Fighter) -> Exchange {
    let a_kills = attacker.kills(blocker);
    let b_kills = blocker.kills(attacker);
    let shrinks = KeywordSet::WITHER.union(KeywordSet::INFECT);
    let fought = match (attacker.strikes_first(), blocker.strikes_first()) {
        // Same step: both connect, whatever happens to either.
        (true, true) | (false, false) => Exchange {
            attacker_dies: b_kills,
            blocker_dies: a_kills,
        },
        (true, false) => {
            let b_after = if !a_kills && attacker.has(shrinks) && attacker.power > 0 {
                Fighter {
                    power: blocker.power - attacker.power,
                    toughness: blocker.toughness - attacker.power,
                    ..blocker
                }
            } else {
                blocker
            };
            Exchange {
                attacker_dies: !a_kills && b_after.kills(attacker),
                blocker_dies: a_kills,
            }
        }
        (false, true) => {
            let a_after = if !b_kills && blocker.has(shrinks) && blocker.power > 0 {
                Fighter {
                    power: attacker.power - blocker.power,
                    toughness: attacker.toughness - blocker.power,
                    ..attacker
                }
            } else {
                attacker
            };
            Exchange {
                attacker_dies: b_kills,
                blocker_dies: !b_kills && a_after.kills(blocker),
            }
        }
    };
    Exchange {
        blocker_dies: fought.blocker_dies || attacker.eats_blockers,
        ..fought
    }
}

/// How much of an attacker's damage still reaches the player through a
/// block (CR 702.19b): nothing, unless it tramples.
fn spillover(attacker: Fighter, blocker: Fighter) -> i32 {
    if attacker.has(KeywordSet::TRAMPLE) {
        (attacker.power - blocker.toughness.max(0)).max(0)
    } else {
        0
    }
}

/// Every id in `ids`, once each, in the order they first appear.
///
/// The order is the input's; the set only answers "seen already?". It is an
/// ordered set and not a hash, so nothing about the answer can depend on a
/// hasher, and not the `Vec` scan it used to be, which made a board of ten
/// thousand tokens a hundred million comparisons.
pub(crate) fn deduped(ids: impl Iterator<Item = ObjectId>) -> Vec<ObjectId> {
    let mut seen = BTreeSet::new();
    ids.filter(|id| seen.insert(*id)).collect()
}

/// Every creature attacking that this seat may have to survive.
///
/// Two sources, because they fail in different ways. `view.combat.attackers`
/// is the whole attack, including what this seat may not block; the engine's
/// pairings are the authority on what is attacking *this* seat and are the
/// one source that survives a view the attack cannot be read out of. In a
/// healthy game the second is a subset of the first and the union is the
/// first, so nothing moves.
fn attacking(view: &PlayerView, options: &[BlockOption]) -> Vec<ObjectId> {
    deduped(
        view.combat
            .attackers
            .iter()
            .map(|a| a.creature)
            .chain(options.iter().flat_map(|o| o.attackers.iter().copied())),
    )
}

/// Which creatures to block with, and what each of them blocks.
///
/// Three rules, in the order a player applies them:
///
/// 1. **Do not die.** If the unblocked attackers aimed at this seat add up
///    to its life total, blocks are made until they do not — with whatever
///    is left, including a creature that only chumps. A creature kept back is
///    worth nothing after the game is over. An attacker the view cannot
///    describe counts here as well: the engine offered a pairing against it,
///    so it exists, and what it will deal is unknown rather than nought.
///    Both heads defend shared life. A walker takes its own hits (CR 508.1b).
///
///    **1b. Keep a walker that would die.** When what is aimed at one of
///    this seat's planeswalkers reaches its loyalty (CR 120.3c, CR 704.5i),
///    a creature worth less than the walker chumps if that block alone
///    brings the damage below the loyalty. A walker that dies either way, or
///    one that survives the hit, is not worth a creature.
/// 2. **Take the good exchanges.** A block where the attacker dies and the
///    blocker lives is free; one where both die is worth making when the
///    attacker is worth at least as much.
/// 3. **Otherwise stay home.** Chump-blocking off a race the seat is not
///    losing throws a creature away for a few points of life.
///
/// Each blocker is assigned to at most one attacker and each attacker gets
/// at most one blocker: multi-blocking is a real option and needs damage
/// *assignment* to be worth anything, which the engine asks separately. The
/// one exception is not a judgement but a legality — menace takes two
/// blockers or none, and [`enforce_menace`] settles that against the finished
/// declaration rather than while it is being built.
#[allow(clippy::too_many_lines)] // pre-committed requirements + two-pass block assignment
pub(crate) fn choose_blocks_with_rules(
    board: &Board,
    options: &[BlockOption],
    life: i32,
    obeying: &[(ObjectId, ObjectId)],
    demands: &[baylee_engine::choice::BlockDemand],
) -> Vec<(ObjectId, ObjectId)> {
    let view = board.view;
    let attacking = attacking(view, options);
    let me = Defender::Player(view.seat);
    let aimed = |id: ObjectId| aimed(board, id);
    let incoming: i32 = attacking
        .iter()
        .filter(|id| aimed(**id) == me)
        .filter_map(|id| board.fighter(*id))
        .map(|f| f.power)
        .sum();
    let mut walkers = walkers_under_attack(board, &attacking);
    // In Archenemy each teammate has a separate lethal threshold. Account
    // for damage already stopped by a required or more profitable block.
    let allied_danger = |id, taken: &BTreeSet<ObjectId>| {
        if view.archenemy().is_none() {
            return false;
        }
        let Defender::Player(ally) = aimed(id) else {
            return false;
        };
        if ally == view.seat || !view.shares_turn(ally, view.seat) {
            return false;
        }
        let power = attacking
            .iter()
            .filter(|&&a| !taken.contains(&a) && aimed(a) == Defender::Player(ally))
            .filter_map(|&a| board.fighter(a))
            .map(|a| a.power.max(0))
            .fold(0, i32::saturating_add);
        view.seat(ally).is_some_and(|p| power >= p.life)
    };
    // Every attacker the engine offered a pairing against that the view
    // cannot describe. `Board::fighter` is three `?` in a row — the object, its
    // power, its toughness — and each of them reads to a caller as "no such
    // attacker". Here that is wrong twice over: it is the engine that named
    // this creature, so it is *there*, and its damage is **unknown** rather
    // than nought. Counted as nought it left `incoming` short and left every
    // blocker with nothing to pair with, which is how this decision answered
    // a lethal attack with no blocks at all.
    let mut unread: Vec<ObjectId> = attacking
        .iter()
        .copied()
        .filter(|id| board.fighter(*id).is_none())
        // Only what the engine offered a pairing against. An id the view
        // still names but nothing can be blocked against is an attacker
        // that has left the battlefield, and that one really is absent.
        // Asked second: it walks every offer, and almost every attacker
        // reads.
        .filter(|id| options.iter().any(|o| o.attackers.contains(id)))
        .collect();
    // The engine offers a pairing per blocker; a creature with nothing it
    // may legally block is not a decision.
    let mut free: Vec<&BlockOption> = options.iter().filter(|o| !o.attackers.is_empty()).collect();

    let mut pairs: Vec<(ObjectId, ObjectId)> = Vec::new();
    let mut used_blockers: BTreeSet<ObjectId> = BTreeSet::new();
    let mut taken: BTreeSet<ObjectId> = BTreeSet::new();
    let mut still_coming = incoming;

    // Pre-commit required blockers (CR 509.1c) before shallow trade and chump
    // passes so forced blocks (such as Provoke or Lure) deduct only the damage
    // they actually stop and leave remaining blockers available to prevent
    // lethal unblocked attackers. When a required single-attacker blocker has
    // another legal attacker of equal or higher demand, pick the best combat
    // exchange among those equal-demand attackers.
    if !obeying.is_empty() {
        let demand_of = |blocker: ObjectId, attacker: ObjectId| -> u32 {
            demands
                .iter()
                .find(|d| d.blocker == blocker && d.attacker == attacker)
                .map_or(0, |d| d.count)
        };
        let mut seen_required: BTreeSet<ObjectId> = BTreeSet::new();
        for &(req_blocker, req_attacker) in obeying {
            if !seen_required.insert(req_blocker) {
                continue;
            }
            let assigned: Vec<ObjectId> = obeying
                .iter()
                .filter(|&&(b, _)| b == req_blocker)
                .map(|&(_, a)| a)
                .collect();
            let chosen_for_blocker: Vec<ObjectId> = if assigned.len() == 1
                && let Some(option) = options.iter().find(|o| o.blocker == req_blocker)
                && let Some(blocker_f) = board.fighter(req_blocker)
            {
                let needed = demand_of(req_blocker, req_attacker);
                if needed > 0 {
                    option
                        .attackers
                        .iter()
                        .copied()
                        .filter(|&a| {
                            demand_of(req_blocker, a) >= needed
                                && view.object(a).is_none_or(|o| {
                                    o.keywords & baylee_cards_dsl::KeywordSet::MENACE.bits() == 0
                                        || a == req_attacker
                                })
                        })
                        .max_by_key(|&a| {
                            let Some(att_f) = board.fighter(a) else {
                                return (false, false, false, 0, std::cmp::Reverse(a.slot()));
                            };
                            let e = exchange(att_f, blocker_f);
                            let saved = att_f.power - spillover(att_f, blocker_f);
                            let at_me = aimed(a) == me;
                            (
                                still_coming >= life && at_me && saved > 0,
                                !e.blocker_dies,
                                e.attacker_dies,
                                saved,
                                std::cmp::Reverse(a.slot()),
                            )
                        })
                        .into_iter()
                        .collect()
                } else {
                    assigned
                }
            } else {
                assigned
            };
            used_blockers.insert(req_blocker);
            for attacker_id in chosen_for_blocker {
                pairs.push((req_blocker, attacker_id));
                unread.retain(|&id| id != attacker_id);
                if taken.insert(attacker_id)
                    && let Some(attacker) = board.fighter(attacker_id)
                    && let Some(blocker) = board.fighter(req_blocker)
                {
                    let saved = attacker.power - spillover(attacker, blocker);
                    if aimed(attacker_id) == me {
                        still_coming -= saved;
                    } else if let Defender::Planeswalker(walker) = aimed(attacker_id)
                        && let Some(entry) = walkers.iter_mut().find(|w| w.id == walker)
                    {
                        entry.coming -= saved;
                    }
                }
            }
        }
    }

    // Pass 1 (`chump_pass = false`, biggest blockers first) takes free blocks
    // and profitable trades, so a large blocker is not spent chumping while a
    // smaller creature beside it could chump instead. Pass 2 (`chump_pass =
    // true`, cheapest blockers first) spends the smallest remaining blockers
    // needed to survive lethal damage or rescue a planeswalker.
    for chump_pass in [false, true] {
        if chump_pass {
            free.sort_by_key(|o| {
                let f = board.fighter(o.blocker);
                (
                    f.map_or(0, |f| f.worth),
                    f.map_or(0, |f| f.power),
                    f.map_or(0, |f| f.toughness),
                    o.blocker.slot(),
                )
            });
        } else {
            free.sort_by_key(|o| {
                let f = board.fighter(o.blocker);
                (
                    -f.map_or(0, |f| f.power),
                    -f.map_or(0, |f| f.toughness),
                    o.blocker.slot(),
                )
            });
        }

        for option in &free {
            if used_blockers.contains(&option.blocker) {
                continue;
            }
            let Some(blocker) = board.fighter(option.blocker) else {
                continue;
            };
            // Read before the pairing, because an attacker nobody can describe
            // is what makes it true in the case this exists for.
            let lethal = !unread.is_empty() || still_coming >= life;
            let survives = |chosen_id: ObjectId, me_saved: i32| {
                survives_with(
                    board,
                    &free,
                    &used_blockers,
                    &taken,
                    &attacking,
                    option.blocker,
                    chosen_id,
                    still_coming - me_saved,
                    life,
                )
            };
            // Of the attackers this creature may block, the one where the
            // exchange is best — and among equals, the one that hits hardest.
            let best = option
                .attackers
                .iter()
                .filter(|id| !taken.contains(id))
                .filter_map(|id| board.fighter(*id).map(|f| (*id, f)))
                .filter(|(id, attacker)| {
                    if chump_pass {
                        return true;
                    }
                    let e = exchange(*attacker, blocker);
                    let saved = attacker.power - spillover(*attacker, blocker);
                    let productive = if e.blocker_dies {
                        e.attacker_dies && attacker.worth >= blocker.worth
                    } else {
                        e.attacker_dies || saved > 0
                    };
                    let me_saved = if aimed(*id) == me { saved } else { 0 };
                    productive && (still_coming < life || survives(*id, me_saved))
                })
                .max_by_key(|(id, attacker)| {
                    let e = exchange(*attacker, blocker);
                    let saved = attacker.power - spillover(*attacker, blocker);
                    let at_me = aimed(*id) == me;
                    let me_saved = if at_me { saved } else { 0 };
                    // `false < true`, so this reads as a preference order: a
                    // block that keeps this seat alive when dying, then the
                    // block the seat needs (its life while it is dying, else a
                    // walker it can keep), then our creature surviving, then
                    // theirs dying, then the hardest hitter, then the lowest
                    // slot to break ties without consulting a clock.
                    (
                        still_coming >= life && at_me && survives(*id, me_saved),
                        if lethal {
                            at_me
                        } else {
                            allied_danger(*id, &taken)
                                || rescues(&walkers, aimed(*id), saved, blocker)
                        },
                        !e.blocker_dies,
                        e.attacker_dies,
                        attacker.power,
                        std::cmp::Reverse(id.slot()),
                    )
                });
            let Some((attacker_id, attacker)) = best else {
                // Nothing readable left to pair with. An unreadable attacker is
                // still an attacker, and a seat that cannot prove it survives
                // chumps: the creature costs one card, and the alternative is
                // the game. It is not offered a *choice* between unreadables —
                // there is nothing to choose on — so it takes the first.
                if chump_pass
                    && lethal
                    && let Some(i) = unread
                        .iter()
                        .position(|id| option.attackers.contains(id) && !taken.contains(id))
                {
                    let attacker_id = unread.remove(i);
                    pairs.push((option.blocker, attacker_id));
                    used_blockers.insert(option.blocker);
                    taken.insert(attacker_id);
                }
                continue;
            };
            let e = exchange(attacker, blocker);
            // What the block actually saves: the attacker's damage, less
            // whatever tramples through anyway.
            let saved = attacker.power - spillover(attacker, blocker);
            let at_me = aimed(attacker_id) == me;
            let worth_it = if lethal && at_me || allied_danger(attacker_id, &taken) {
                // Rule 1. Any block that stops damage is worth making, and a
                // creature that dies for it has done its job.
                saved > 0
            } else if !lethal && rescues(&walkers, aimed(attacker_id), saved, blocker) {
                // Rule 1b.
                true
            } else if !e.blocker_dies {
                // Rule 2a. Free: nothing of ours dies.
                e.attacker_dies || saved > 0
            } else {
                // Rule 2b. A trade, judged by what each side costs.
                e.attacker_dies && attacker.worth >= blocker.worth
            };
            if worth_it {
                pairs.push((option.blocker, attacker_id));
                used_blockers.insert(option.blocker);
                taken.insert(attacker_id);
                if at_me {
                    still_coming -= saved;
                } else if let Defender::Planeswalker(walker) = aimed(attacker_id)
                    && let Some(entry) = walkers.iter_mut().find(|w| w.id == walker)
                {
                    entry.coming -= saved;
                }
            }
        }
    }
    enforce_menace(board, options, &mut pairs);
    enforce_co_blockers(board, options, obeying, &mut pairs);
    pairs
}

fn static_modifiers_on(
    view: &PlayerView,
    object: &PublicObject,
) -> Vec<(ObjectId, baylee_cards_dsl::Modifier)> {
    let mut out = Vec::new();
    let push_list = |out: &mut Vec<(ObjectId, baylee_cards_dsl::Modifier)>,
                     src: ObjectId,
                     abilities: &'static [baylee_cards_dsl::AbilityDef],
                     attached_only: bool| {
        for ab in abilities {
            if let baylee_cards_dsl::AbilityDef::Static(sa) = ab {
                let ok = if attached_only {
                    matches!(
                        sa.filter,
                        baylee_cards_dsl::Filter::Enchanted | baylee_cards_dsl::Filter::Equipped
                    )
                } else {
                    matches!(
                        sa.filter,
                        baylee_cards_dsl::Filter::This
                            | baylee_cards_dsl::Filter::Any
                            | baylee_cards_dsl::Filter::CREATURE
                    )
                };
                if ok {
                    out.push((src, sa.modifier));
                }
            }
        }
    };
    if let Some(rules) = object
        .rules
        .or_else(|| object.card.map(baylee_view::RulesFace::from))
        && let Some(def) = baylee_cards::by_index(rules.card)
        && !def.faces.is_empty()
    {
        push_list(
            &mut out,
            object.id,
            def.abilities_for_face(usize::from(rules.face)),
            false,
        );
    } else if let Some(token) = object.token
        && let Some(def) = baylee_cards::tokens::by_token_id(token)
    {
        push_list(&mut out, object.id, def.abilities, false);
    }
    for src in &object.ability_sources {
        if let Some(rules) = src.rules
            && let Some(def) = baylee_cards::by_index(rules.card)
            && !def.faces.is_empty()
        {
            push_list(
                &mut out,
                object.id,
                def.abilities_for_face(usize::from(rules.face)),
                false,
            );
        }
    }
    for att in &view.battlefield {
        if att.attached_to == Some(object.id)
            && let Some(rules) = att
                .rules
                .or_else(|| att.card.map(baylee_view::RulesFace::from))
            && let Some(def) = baylee_cards::by_index(rules.card)
            && !def.faces.is_empty()
        {
            push_list(
                &mut out,
                att.id,
                def.abilities_for_face(usize::from(rules.face)),
                true,
            );
        }
    }
    out
}

pub(crate) fn board_has_special_block_rules(view: &PlayerView) -> bool {
    view.battlefield.iter().any(|obj| {
        static_modifiers_on(view, obj).into_iter().any(|(_, m)| {
            matches!(
                m,
                baylee_cards_dsl::Modifier::MustBeBlockedByAtLeastIfAble(_)
                    | baylee_cards_dsl::Modifier::CantBlockUnlessCoBlockers { .. }
                    | baylee_cards_dsl::Modifier::CantBlockUnlessGreaterPowerBlocks
            )
        })
    })
}

fn blocker_group_ok(
    agent: &crate::HeuristicAgent,
    view: &PlayerView,
    blocker_id: ObjectId,
    group: &[ObjectId],
) -> bool {
    let Some(obj) = view.object(blocker_id) else {
        return true;
    };
    for (src_id, m) in static_modifiers_on(view, obj) {
        match m {
            baylee_cards_dsl::Modifier::CantBlockUnlessCoBlockers { min_others, filter } => {
                let count = group
                    .iter()
                    .copied()
                    .filter(|&other_id| {
                        other_id != blocker_id
                            && view.object(other_id).is_some_and(|other| {
                                agent
                                    .filter_matches(
                                        filter,
                                        view,
                                        other,
                                        baylee_cards_dsl::ZoneRef::Battlefield,
                                        Some(src_id),
                                    )
                                    .unwrap_or(true)
                            })
                    })
                    .count();
                if count < usize::from(min_others) {
                    return false;
                }
            }
            baylee_cards_dsl::Modifier::CantBlockUnlessGreaterPowerBlocks => {
                let my_power = obj.power.unwrap_or(0);
                let ok = group.iter().copied().any(|other_id| {
                    other_id != blocker_id
                        && view
                            .object(other_id)
                            .is_some_and(|other| other.power.unwrap_or(0) > my_power)
                });
                if !ok {
                    return false;
                }
            }
            _ => {}
        }
    }
    true
}

fn enforce_co_blockers(
    board: &Board,
    _options: &[BlockOption],
    obeying: &[(ObjectId, ObjectId)],
    pairs: &mut Vec<(ObjectId, ObjectId)>,
) {
    let view = board.view;
    if !board_has_special_block_rules(view) {
        return;
    }
    let agent = crate::HeuristicAgent::new(crate::AIProfile::STEADY);
    loop {
        let group = deduped(pairs.iter().map(|&(b, _)| b));
        let bad: Vec<ObjectId> = group
            .iter()
            .copied()
            .filter(|&b| {
                !obeying.iter().any(|&(ob, _)| ob == b)
                    && !blocker_group_ok(&agent, view, b, &group)
            })
            .collect();
        if bad.is_empty() {
            break;
        }
        pairs.retain(|(b, _)| !bad.contains(b));
    }
}

pub(crate) fn enforce_co_attackers(
    agent: &crate::HeuristicAgent,
    view: &PlayerView,
    chosen: Vec<(ObjectId, Defender)>,
    required: &[ObjectId],
    minimum_required: Option<u32>,
) -> Vec<(ObjectId, Defender)> {
    let any_co = view.battlefield.iter().any(|obj| {
        static_modifiers_on(view, obj).into_iter().any(|(_, m)| {
            matches!(
                m,
                baylee_cards_dsl::Modifier::CantAttackUnlessCoAttackers { .. }
                    | baylee_cards_dsl::Modifier::CantAttackUnlessGreaterPowerAttacks
            )
        })
    });
    if !any_co || chosen.is_empty() {
        return chosen;
    }
    let attacker_ok = |attacker_id: ObjectId, group: &[ObjectId]| -> bool {
        let Some(obj) = view.object(attacker_id) else {
            return true;
        };
        for (src_id, m) in static_modifiers_on(view, obj) {
            match m {
                baylee_cards_dsl::Modifier::CantAttackUnlessCoAttackers { min_others, filter } => {
                    let count = group
                        .iter()
                        .copied()
                        .filter(|&other_id| {
                            other_id != attacker_id
                                && view.object(other_id).is_some_and(|other| {
                                    agent
                                        .filter_matches(
                                            filter,
                                            view,
                                            other,
                                            baylee_cards_dsl::ZoneRef::Battlefield,
                                            Some(src_id),
                                        )
                                        .unwrap_or(true)
                                })
                        })
                        .count();
                    if count < usize::from(min_others) {
                        return false;
                    }
                }
                baylee_cards_dsl::Modifier::CantAttackUnlessGreaterPowerAttacks => {
                    let my_power = obj.power.unwrap_or(0);
                    let ok = group.iter().copied().any(|other_id| {
                        other_id != attacker_id
                            && view
                                .object(other_id)
                                .is_some_and(|other| other.power.unwrap_or(0) > my_power)
                    });
                    if !ok {
                        return false;
                    }
                }
                _ => {}
            }
        }
        true
    };
    let min_req = minimum_required.map_or(required.len(), |n| n as usize);
    let mut kept = chosen;
    loop {
        let group: Vec<ObjectId> = kept.iter().map(|&(c, _)| c).collect();
        let req_count = kept.iter().filter(|(c, _)| required.contains(c)).count();
        let bad: Vec<ObjectId> = group
            .iter()
            .copied()
            .filter(|&c| !attacker_ok(c, &group))
            .collect();
        if bad.is_empty() {
            break;
        }
        let before = kept.len();
        kept.retain(|&(c, _)| !bad.contains(&c) || (required.contains(&c) && req_count <= min_req));
        if kept.len() == before {
            break;
        }
    }
    kept
}

/// Whether this seat can survive `remaining` incoming damage after
/// `current_blocker` blocks `chosen_id`, using the other unused blockers in
/// `free` against the remaining attackers aimed at this seat.
#[allow(clippy::too_many_arguments)]
fn survives_with(
    board: &Board,
    free: &[&BlockOption],
    used_blockers: &BTreeSet<ObjectId>,
    taken: &BTreeSet<ObjectId>,
    attacking: &[ObjectId],
    current_blocker: ObjectId,
    chosen_id: ObjectId,
    remaining: i32,
    life: i32,
) -> bool {
    if remaining < life {
        return true;
    }
    let other_blockers = free
        .iter()
        .filter(|b| b.blocker != current_blocker && !used_blockers.contains(&b.blocker))
        .count();
    if other_blockers == 0 {
        return false;
    }
    let me = Defender::Player(board.view.seat);
    let mut other_saved: Vec<i32> = attacking
        .iter()
        .copied()
        .filter(|&other_id| {
            other_id != chosen_id
                && !taken.contains(&other_id)
                && aimed(board, other_id) == me
                && free.iter().any(|b| {
                    b.blocker != current_blocker
                        && !used_blockers.contains(&b.blocker)
                        && b.attackers.contains(&other_id)
                })
        })
        .filter_map(|other_id| board.fighter(other_id).map(|f| f.power))
        .collect();
    other_saved.sort_unstable_by_key(|&p| std::cmp::Reverse(p));
    let max_other: i32 = other_saved.into_iter().take(other_blockers).sum();
    remaining - max_other < life
}

/// What an attacker is aimed at (CR 508.1b). Both heads map to the captain
/// when estimating damage to shared life. One the view does not describe
/// is taken to be aimed at this seat, the reading that cannot cost the game.
fn aimed(board: &Board, id: ObjectId) -> Defender {
    let me = board.view.seat;
    match board.aim(id) {
        Some(aim) if !board.view.defends_life(me, aim) => aim,
        _ => Defender::Player(me),
    }
}

/// One of this seat's planeswalkers under attack.
struct Besieged {
    id: ObjectId,
    /// Unblocked power aimed at it.
    coming: i32,
    loyalty: i32,
    mana_value: u32,
}

fn walkers_under_attack(board: &Board, attacking: &[ObjectId]) -> Vec<Besieged> {
    let mut walkers: Vec<Besieged> = Vec::new();
    for id in attacking {
        let Defender::Planeswalker(walker) = aimed(board, *id) else {
            continue;
        };
        let Some(object) = board
            .object(walker)
            .filter(|o| board.view.shares_turn(o.controller, board.view.seat))
        else {
            continue;
        };
        let power = board.fighter(*id).map_or(0, |f| f.power.max(0));
        match walkers.iter_mut().find(|w| w.id == walker) {
            Some(entry) => entry.coming += power,
            None => walkers.push(Besieged {
                id: walker,
                coming: power,
                loyalty: i32::from(object.counter_count(baylee_view::CounterKind::Loyalty)),
                mana_value: object.mana_value,
            }),
        }
    }
    walkers
}

/// Whether a block that stops `saved` of an attacker aimed at `target`
/// keeps that walker: it dies unblocked, lives blocked, and is worth more
/// than the blocker.
fn rescues(walkers: &[Besieged], target: Defender, saved: i32, blocker: Fighter) -> bool {
    let Defender::Planeswalker(walker) = target else {
        return false;
    };
    walkers.iter().any(|w| {
        w.id == walker
            && w.coming >= w.loyalty
            && w.coming - saved < w.loyalty
            && blocker.worth < w.mana_value
    })
}

/// Menace (CR 702.111b): two blockers or none, never one.
///
/// The loop above pairs one blocker with one attacker by construction, so
/// left alone it answers a menace attacker with exactly the declaration the
/// rules forbid — and `Engine::declare_blockers` refuses the **whole**
/// answer, not the offending pair. One illegal block therefore costs every
/// other block in the same declaration, which is why this is a pass over the
/// finished list rather than a judgement made per attacker: it can see the
/// answer that is actually going to be sent.
///
/// Where a second blocker exists it is added, because the alternative is
/// dropping a block the loop already decided was worth making, and in the
/// lethal case that is the game. The one added is the *cheapest* that may
/// legally be paired, since it is being spent to satisfy a rule rather than
/// to win an exchange — the deeper profiles reach this through `search`,
/// which evaluates the two-blocker leaf on its own merits instead.
///
/// It reads menace off the view's projected keywords, so a granted or
/// removed one counts (CR 613.1). An attacker the view cannot describe at
/// all is the one case it cannot answer: `Board::fighter` is `None` there, so
/// nothing can be read about it, menace included — see the chump-block
/// branch above, which is the same gap seen from the other side.
fn enforce_menace(board: &Board, options: &[BlockOption], pairs: &mut Vec<(ObjectId, ObjectId)>) {
    let bounds: Vec<AttackerBound> = deduped(pairs.iter().map(|(_, attacker)| *attacker))
        .into_iter()
        .filter(|&attacker| {
            board
                .fighter(attacker)
                .is_some_and(|f| f.has(KeywordSet::MENACE))
        })
        .map(|attacker| AttackerBound {
            attacker,
            min_blockers: 2,
            max_blockers: u32::MAX,
        })
        .collect();
    keep_bounds(board, options, &bounds, pairs);
}

/// A finished declaration brought inside the blocker bounds a question
/// states (`Pending::ChooseBlockers::bounds`, CR 509.1b): an attacker
/// blocked by fewer than its least gets the cheapest spare blockers that may
/// legally be paired with it, or, where too few are spare, no blockers at
/// all; one blocked by more than its most keeps the blockers named first.
///
/// [`enforce_menace`] is this pass over the bounds the view implies, for a
/// board without a question; an answer to the engine is held to the bounds
/// the question states, which are the ones `apply` holds it to.
pub(crate) fn keep_bounds(
    board: &Board,
    options: &[BlockOption],
    bounds: &[AttackerBound],
    pairs: &mut Vec<(ObjectId, ObjectId)>,
) {
    for bound in bounds {
        let on = |pairs: &[(ObjectId, ObjectId)]| {
            pairs
                .iter()
                .filter(|(_, attacker)| *attacker == bound.attacker)
                .count()
        };
        let least = usize::try_from(bound.min_blockers).unwrap_or(usize::MAX);
        let most = usize::try_from(bound.max_blockers).unwrap_or(usize::MAX);
        let count = on(pairs);
        if count == 0 {
            continue;
        }
        if most < least {
            pairs.retain(|(_, attacker)| *attacker != bound.attacker);
            continue;
        }
        if count > most {
            let mut kept = 0;
            pairs.retain(|(_, attacker)| {
                if *attacker != bound.attacker {
                    return true;
                }
                kept += 1;
                kept <= most
            });
            continue;
        }
        if count >= least {
            continue;
        }
        let mut spare: Vec<&BlockOption> = options
            .iter()
            .filter(|o| o.attackers.contains(&bound.attacker))
            .filter(|o| !pairs.iter().any(|(blocker, _)| *blocker == o.blocker))
            .collect();
        if count + spare.len() < least {
            pairs.retain(|(_, attacker)| *attacker != bound.attacker);
            continue;
        }
        spare.sort_by_key(|o| {
            let f = board.fighter(o.blocker);
            (
                f.map_or(0, |f| f.power),
                f.map_or(0, |f| f.toughness),
                o.blocker.slot(),
            )
        });
        pairs.extend(
            spare
                .iter()
                .take(least - count)
                .map(|o| (o.blocker, bound.attacker)),
        );
    }
}

/// Whether `blocker` could plausibly be paired with `attacker`.
///
/// An *estimate*, and the only one in this file: on the attacking side the
/// engine has not enumerated anything yet, so evasion has to be guessed at
/// from the keywords both sides carry. It covers the case that decides most
/// attacks — a flyer the defender has nothing to catch it with — and errs
/// toward "yes, it can block", which makes the agent attack less rather
/// than throw creatures away. When it is the *defender's* turn to decide,
/// nothing is guessed: [`choose_blocks`] reads the pairings the engine
/// offered.
pub(crate) fn could_block(attacker: Fighter, blocker: Fighter) -> bool {
    if attacker.has(KeywordSet::UNBLOCKABLE) || blocker.has(KeywordSet::CANT_BLOCK) {
        return false;
    }
    if attacker.has(KeywordSet::FLYING)
        && !blocker.has(KeywordSet::FLYING)
        && !blocker.has(KeywordSet::REACH)
    {
        return false;
    }
    if attacker.has(KeywordSet::HORSEMANSHIP) && !blocker.has(KeywordSet::HORSEMANSHIP) {
        return false;
    }
    if attacker.has(KeywordSet::SKULK) && blocker.power > attacker.power {
        return false;
    }
    true
}

/// Which of the creatures the engine offered should actually attack.
///
/// The squad used to attack in full every turn, which throws a 1/1 into a
/// 4/4 for as long as the game lasts. A creature swings when one of these
/// holds:
///
/// - **The attack wins.** Total power at least the victim's life: nothing
///   held back matters after that.
/// - **Vigilance.** It does not tap, so attacking costs nothing.
/// - **Nothing kills it.** No untapped creature the victim controls both
///   could block it and would survive doing so.
/// - **The trade is good.** The best block the defender has still loses
///   them something worth at least as much.
///
/// The defender is assumed to make their *best* block against each
/// attacker independently, which over-estimates them — one blocker cannot
/// answer two attackers — and that is the safe direction to be wrong in.
///
/// None of these rules looks at the turn after. What this returns, and what
/// the search returns, passes `hold_back_for_the_crack_back` before it is
/// sent.
pub(crate) fn choose_attackers(
    board: &Board,
    squad: &[ObjectId],
    victim: baylee_core::ids::PlayerId,
) -> Vec<ObjectId> {
    let view = board.view;
    let defenders: Vec<Fighter> = view
        .combat_permanents(victim)
        .filter(|o| {
            o.types.contains(baylee_core::types::TypeSet::CREATURE)
                && !o.status.contains(baylee_view::ObjectStatus::TAPPED)
        })
        .filter_map(Fighter::from_object)
        .collect();
    let total: i32 = squad
        .iter()
        .filter_map(|id| board.fighter(*id))
        .map(|f| f.power)
        .sum();
    let lethal = total >= view.seat(victim).map_or(i32::MAX, |s| s.life);

    squad
        .iter()
        .copied()
        .filter(|id| {
            let Some(attacker) = board.fighter(*id) else {
                return false;
            };
            if lethal || attacker.has(KeywordSet::VIGILANCE) {
                return true;
            }
            // The worst the defender can do to this attacker.
            !defenders
                .iter()
                .filter(|b| could_block(attacker, **b))
                .map(|b| exchange(attacker, *b))
                .any(|e| e.attacker_dies && !e.blocker_dies)
                && !defenders
                    .iter()
                    .filter(|b| could_block(attacker, **b))
                    .any(|b| {
                        let e = exchange(attacker, *b);
                        e.attacker_dies && b.worth < attacker.worth
                    })
        })
        .collect()
}

/// Never leave the table unable to survive the swing back.
///
/// The owner's #123 game: a 75/75 first striker attacked, and on the house
/// AI's turn it was still tapped, so nothing on the other side could block
/// and every rule above said "swing". Eight creatures went, dealt sixteen
/// into twenty, and stayed tapped through the next turn (CR 502.3 untaps
/// only the active player's permanents), when the 75/75 untapped and walked
/// into a table the engine could offer no block on. Only EXPERT prices that
/// retaliation (`search`, `lookahead >= 2`); the other four profiles did
/// exactly this, the default among them.
///
/// So like `enforce_menace` this is a pass over the **finished** answer and
/// runs for every profile: "do not die" is block rule 1 seen from the other
/// side, not a skill level. If the attack does not end the game, and what
/// some hostile seat could swing back with would get through what stays
/// home, creatures are held back one at a time — the one that stops the most,
/// the cheapest on a tie — until it would not. A table that dies next turn
/// whatever it keeps home attacks as it meant to, since holding back buys it
/// nothing. Whether the attack ends the game is the caller's
/// `attack_is_lethal`: the search's proof or [`breaks_through`], asked
/// once per decision.
///
/// What comes back is every creature a hostile seat controls, tapped or
/// phased out or not: it phases in and untaps first (CR 502.1, 502.3), and
/// none of it is summoning sick by then (CR 302.6).
/// Defender stays home. What blocks is what is untapped now and not
/// attacking, plus a vigilant attacker (CR 702.20b), paired through the same
/// [`Fighter`] model the rest of this file uses — flying needs flying or
/// reach, menace needs two, trample pushes the excess through a chump.
///
/// Estimate each hostile turn separately, pooling both boards in Two-Headed
/// Giant. Blocking does not tap a creature. Damage accumulated across turns
/// is not modelled, and neither is
/// commander damage or poison. Double strike is twice the power, and with
/// trample its second step meets no blocker at all (CR 702.19d). Deathtouch
/// makes one point lethal damage (CR 702.2c), which is not read into a
/// trampler's excess here, so a deathtouch trampler is undercounted.
pub(crate) fn hold_back_for_the_crack_back(
    board: &Board,
    going: Vec<ObjectId>,
    victim: PlayerId,
    attack_is_lethal: bool,
    hostile: impl Fn(PlayerId) -> bool,
) -> Vec<ObjectId> {
    let view = board.view;
    let Some(life) = view.seat(view.seat).map(|s| s.life) else {
        return going;
    };
    // What each seat still in the game could swing back with. The victim's
    // is nothing when this attack ends them.
    let threats: Vec<Vec<Fighter>> = view
        .seats
        .iter()
        .filter(|s| !s.has_lost() && hostile(s.player))
        .filter(|s| !view.two_headed_giant() || s.player == victim)
        .filter(|s| !(attack_is_lethal && s.player == victim))
        .map(|s| {
            creatures(board, s.player, |_| true)
                .into_iter()
                .filter(|f| {
                    !f.has(KeywordSet::DEFENDER) && !f.has(KeywordSet::CANT_ATTACK) && f.power > 0
                })
                .collect()
        })
        .collect();
    let dies = |going: &[ObjectId]| -> i32 {
        let mut sorted = going.to_vec();
        sorted.sort_unstable();
        let home = creatures(board, view.seat, |o| {
            ready(o)
                && (sorted.binary_search(&o.id).is_err()
                    || o.keywords & KeywordSet::VIGILANCE.bits() != 0)
        });
        threats.iter().map(|t| through(t, &home)).max().unwrap_or(0)
    };
    if dies(&going) < life {
        return going;
    }
    let mut kept = going.clone();
    loop {
        // A vigilant attacker defends from where it is; keeping it home
        // would cost its damage and stop nothing more.
        let pick = kept
            .iter()
            .enumerate()
            .filter(|(_, id)| {
                board
                    .fighter(**id)
                    .is_some_and(|f| !f.has(KeywordSet::VIGILANCE))
            })
            .min_by_key(|(i, id)| {
                let mut rest = kept.clone();
                rest.remove(*i);
                let f = board.fighter(**id);
                (
                    dies(&rest),
                    f.map_or(0, |f| f.worth),
                    f.map_or(0, |f| f.power),
                    id.slot(),
                )
            })
            .map(|(i, _)| i);
        let Some(i) = pick else {
            return going;
        };
        kept.remove(i);
        if dies(&kept) < life {
            return kept;
        }
    }
}

/// Whether `going` kills `victim` this combat (CR 704.5a): what gets past
/// the victim's untapped creatures, by the same estimate [`through`] makes
/// for the swing back, reaches their life.
///
/// The estimate every profile has, where only the searching ones have a
/// proof, and the search gives up on more than sixteen creatures a side.
/// Its defender blocks greedily, the attacker with the fewest possible
/// blockers first; a cleverer assignment could keep more out, so a close
/// race can read as lethal here. Lifelink, first strike and damage
/// prevention are not in it.
pub(crate) fn breaks_through(board: &Board, going: &[ObjectId], victim: PlayerId) -> bool {
    let attackers: Vec<Fighter> = going.iter().filter_map(|&id| board.fighter(id)).collect();
    board
        .view
        .seat(victim)
        .is_some_and(|s| through(&attackers, &creatures(board, victim, ready)) >= s.life)
}

/// How much of `attackers` reaches `victim` past the creatures `victim` has
/// ready to block, measured as [`breaks_through`] measures it.
pub(crate) fn through_to(view: &PlayerView, attackers: &[Fighter], victim: PlayerId) -> i32 {
    // What the Ring gives is its bearer's as an attacker, so the blockers
    // are read without it.
    through(attackers, &standing(view, false, victim, ready))
}

/// What each creature in `going` attacks when the attack does not win: the
/// victim, and one of their planeswalkers with as much as it takes to kill
/// it (CR 120.3c, CR 704.5i).
///
/// *Whether* a walker is attacked is the rule it always was: the cheapest
/// one the victim controls whose loyalty the squad's power reaches, never
/// one it could only chip. *How much* goes at it is what changed. The whole
/// squad used to go, so a board that doubled every turn spent all of it on a
/// commander walker recast every turn, and its controller's life never moved
/// (self-play r001 #431). Now the walker gets the weakest attackers, fewest
/// first, until what [`through`] lets past every untapped creature the
/// victim has reaches its loyalty — the walker dies even if every blocker
/// stands in front of it — and the rest go at the player. What the walker
/// does not need is pressure on the player, and costs the walker plan
/// nothing. A walker the blockers could save whatever is sent is still sent
/// the whole squad, as before: the defender then has to spend its blocks on
/// it.
///
/// An attack that wins does not come here. It goes at the player whole,
/// because a walker plan is worth nothing after the game is over.
pub(crate) fn aim(
    board: &Board,
    victim: PlayerId,
    going: &[ObjectId],
    defenders: &[Defender],
) -> Vec<(ObjectId, Defender)> {
    let player = Defender::Player(victim);
    let power: i32 = going
        .iter()
        .filter_map(|&id| board.object(id))
        .map(|o| i32::from(o.power.unwrap_or(0)))
        .sum();
    let walker = defenders
        .iter()
        .filter_map(|&d| {
            let Defender::Planeswalker(id) = d else {
                return None;
            };
            let walker = board.object(id)?;
            if !board.view.shares_turn(walker.controller, victim) {
                return None;
            }
            let loyalty = i32::from(walker.counter_count(baylee_view::CounterKind::Loyalty));
            (loyalty > 0 && loyalty <= power).then_some((loyalty, d))
        })
        .min_by_key(|(loyalty, _)| *loyalty);
    let Some((loyalty, walker)) = walker else {
        return going.iter().map(|&id| (id, player)).collect();
    };
    // Weakest first, so what the walker takes is what the player misses
    // least; the lowest slot breaks ties without consulting a clock.
    let mut squad: Vec<(ObjectId, Fighter)> = going
        .iter()
        .filter_map(|&id| board.fighter(id).map(|f| (id, f)))
        .collect();
    squad.sort_by_key(|(id, f)| (f.power, f.worth, id.slot()));
    let fighters: Vec<Fighter> = squad.iter().map(|(_, f)| *f).collect();
    let blockers = creatures(board, victim, ready);
    let kills = |n: usize| through(&fighters[..n], &blockers) >= loyalty;
    // The fewest that kill it, by bisection: `through` is a greedy block and
    // not promised monotone in the attackers, so `hi` is only ever a count
    // that was measured to kill, and the answer is one.
    let mut hi = fighters.len();
    if !kills(hi) {
        return going.iter().map(|&id| (id, walker)).collect();
    }
    let mut lo = 0;
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if kills(mid) {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    let mut sent: Vec<ObjectId> = squad[..hi].iter().map(|(id, _)| *id).collect();
    sent.sort_unstable();
    going
        .iter()
        .map(|&id| {
            let at = if sent.binary_search(&id).is_ok() {
                walker
            } else {
                player
            };
            (id, at)
        })
        .collect()
}

/// `seat`'s creatures on the battlefield that pass `keep`, phased out or
/// not, as they will be at the next combat: damage marked now is gone by
/// then (CR 514.2).
pub(crate) fn creatures(
    board: &Board,
    seat: PlayerId,
    keep: impl Fn(&PublicObject) -> bool,
) -> Vec<Fighter> {
    standing(board.view, board.reads_ring(), seat, keep)
}

/// [`creatures`] without a board, `ring` as [`Fighter::in_view`] takes it.
fn standing(
    view: &PlayerView,
    ring: bool,
    seat: PlayerId,
    keep: impl Fn(&PublicObject) -> bool,
) -> Vec<Fighter> {
    view.combat_permanents(seat)
        .filter(|o| o.types.contains(TypeSet::CREATURE) && keep(o))
        .filter_map(|o| {
            Fighter::in_view(view, ring, o).map(|mut f| {
                f.toughness += i32::from(o.damage);
                f
            })
        })
        .collect()
}

/// Able to block now and through the next turn: untapped, and phased in —
/// ours phase back in only on our own untap step (CR 502.1).
pub(crate) fn ready(o: &PublicObject) -> bool {
    !o.status.contains(ObjectStatus::TAPPED) && !o.status.contains(ObjectStatus::PHASED_OUT)
}

/// How much of `attackers` gets past `blockers`, each blocker used once.
///
/// Greedy, and on purpose: the attacker with the fewest possible blockers is
/// answered first, so a lone reach creature is not spent on a ground beater
/// while a flyer walks in, and the biggest goes first among equals. Each
/// takes the blocker that lets the least through, the cheapest on a tie; a
/// menace attacker takes two or nothing. Whatever is left over then stands
/// in front of a trampler as well, since every extra blocker's toughness is
/// damage kept off the player (CR 702.19b).
pub(crate) fn through(attackers: &[Fighter], blockers: &[Fighter]) -> i32 {
    let mut free: Vec<Fighter> = blockers.to_vec();
    // Double strike is twice the damage, and with trample the second step
    // meets no blocker (CR 702.19d), so a wall of toughness T lets 2P - T
    // through: the arithmetic of one attacker with twice the power.
    let mut order: Vec<Fighter> = attackers
        .iter()
        .map(|a| {
            if a.has(KeywordSet::DOUBLE_STRIKE) {
                Fighter {
                    power: a.power * 2,
                    ..*a
                }
            } else {
                *a
            }
        })
        .collect();
    order.sort_by_key(|a| {
        (
            free.iter().filter(|b| could_block(*a, **b)).count(),
            std::cmp::Reverse(a.power),
        )
    });
    let mut total = 0;
    // Tramplers that were blocked and still push damage through, with the
    // damage left, for the leftover blockers below.
    let mut spilling: Vec<(Fighter, i32)> = Vec::new();
    for a in order {
        let need = if a.has(KeywordSet::MENACE) { 2 } else { 1 };
        let mut able: Vec<usize> = (0..free.len())
            .filter(|&i| could_block(a, free[i]))
            .collect();
        if able.len() < need {
            total += a.power.max(0);
            continue;
        }
        able.sort_by_key(|&i| (spillover(a, free[i]), free[i].worth));
        let mut chosen: Vec<usize> = able.into_iter().take(need).collect();
        let wall = Fighter {
            toughness: chosen.iter().map(|&i| free[i].toughness.max(0)).sum(),
            ..free[chosen[0]]
        };
        let spill = spillover(a, wall);
        total += spill;
        if spill > 0 {
            spilling.push((a, spill));
        }
        chosen.sort_unstable_by(|x, y| y.cmp(x));
        for i in chosen {
            free.remove(i);
        }
    }
    free.sort_by_key(|b| b.worth);
    for b in free {
        let biggest = spilling
            .iter_mut()
            .filter(|(a, left)| *left > 0 && could_block(*a, b))
            .max_by_key(|(_, left)| *left);
        if let Some((_, left)) = biggest {
            let soaked = (*left).min(b.toughness.max(0));
            *left -= soaked;
            total -= soaked;
        }
    }
    total
}

/// The attack `chosen` made legal: every creature the question says must
/// attack does (CR 508.1d), and a creature sent at something it may not
/// attack (CR 508.1c) goes at the first thing it may.
///
/// What the seat chose stands wherever the rules allow it; a creature that
/// must attack and was left home goes where the seat sent most of its
/// attack, or, failing that, at the first thing it may attack. The engine
/// refuses a declaration that breaks either rule, and a house answer it
/// refuses leaves a timed-out seat with nothing that plays.
pub(crate) fn obey_attack_rules(
    mut chosen: Vec<(ObjectId, Defender)>,
    required: &[ObjectId],
    alone: &[ObjectId],
    minimum_required: Option<u32>,
    limits: &[baylee_engine::choice::AttackLimit],
    defenders: &[Defender],
) -> Vec<(ObjectId, Defender)> {
    let allowed = |creature: ObjectId| -> &[Defender] {
        limits
            .iter()
            .find(|l| l.creature == creature)
            .map_or(defenders, |l| l.defenders.as_slice())
    };
    let minimum = minimum_required.map_or(required.len(), |n| n as usize);
    // A solo attack may satisfy the whole requirement, but can never be
    // combined with another creature merely because both are mandatory.
    if let Some(&(creature, defender)) = chosen.first()
        && alone.contains(&creature)
        && minimum <= usize::from(required.contains(&creature))
    {
        return allowed(creature)
            .iter()
            .copied()
            .find(|at| *at == defender)
            .or_else(|| allowed(creature).first().copied())
            .map_or_default(|at| vec![(creature, at)]);
    }
    chosen.retain(|(creature, _)| !alone.contains(creature));
    for (creature, defender) in &mut chosen {
        let may = allowed(*creature);
        if !may.contains(defender)
            && let Some(first) = may.first()
        {
            *defender = *first;
        }
    }
    let aimed = chosen.first().map(|(_, d)| *d);
    for &creature in required {
        if chosen
            .iter()
            .filter(|(id, _)| required.contains(id))
            .count()
            >= minimum
        {
            break;
        }
        if alone.contains(&creature) {
            continue;
        }
        if chosen.iter().any(|(c, _)| *c == creature) {
            continue;
        }
        let may = allowed(creature);
        let at = aimed
            .filter(|d| may.contains(d))
            .or_else(|| may.first().copied());
        if let Some(defender) = at {
            chosen.push((creature, defender));
        }
    }
    if chosen
        .iter()
        .filter(|(id, _)| required.contains(id))
        .count()
        < minimum
    {
        return required
            .iter()
            .find(|id| alone.contains(id))
            .and_then(|&id| allowed(id).first().map(|&at| vec![(id, at)]))
            .unwrap_or_default();
    }
    chosen
}

/// The blocks `chosen` made legal where the question states requirements
/// (CR 509.1c): every blocker the question's `obeying` declaration uses
/// blocks as it says there, and the seat's own choice stands for every
/// other blocker.
///
/// `obeying` is one declaration the engine accepts, and adding blocks by
/// other creatures obeys no fewer requirements, so the merge is accepted
/// as long as menace still has its two blockers or none (CR 702.111b): a
/// menace attacker the seat's own pairs left with one — its partner was
/// taken for a requirement — is not blocked at all. `obeying`'s own
/// menace blocks come in twos and are all kept, so the pair dropped is
/// always the seat's. `menace` says whether an attacker has menace.
pub(crate) fn obey_block_rules(
    chosen: Vec<(ObjectId, ObjectId)>,
    obeying: &[(ObjectId, ObjectId)],
    menace: impl Fn(ObjectId) -> bool,
) -> Vec<(ObjectId, ObjectId)> {
    if obeying.is_empty() {
        return chosen;
    }
    let mut blocks: Vec<(ObjectId, ObjectId)> = obeying.to_vec();
    blocks.extend(
        chosen
            .into_iter()
            .filter(|(blocker, _)| !obeying.iter().any(|(b, _)| b == blocker)),
    );
    let alone: Vec<ObjectId> = deduped(blocks.iter().map(|(_, attacker)| *attacker))
        .into_iter()
        .filter(|attacker| {
            menace(*attacker) && blocks.iter().filter(|(_, a)| a == attacker).count() == 1
        })
        .collect();
    blocks.retain(|(_, attacker)| !alone.contains(attacker));
    blocks
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(power: i32, toughness: i32, keywords: KeywordSet) -> Fighter {
        Fighter {
            power,
            toughness,
            keywords: keywords.bits(),
            worth: 2,
            eats_blockers: false,
        }
    }

    /// A 2/2 into a 2/2 kills both ways.
    #[test]
    fn an_even_trade_kills_both() {
        let e = exchange(f(2, 2, KeywordSet::EMPTY), f(2, 2, KeywordSet::EMPTY));
        assert!(e.attacker_dies && e.blocker_dies);
    }

    /// First strike on one side and lethal damage with it: the other never
    /// swings back. This is the case a pair of `>=` comparisons gets wrong.
    #[test]
    fn first_strike_that_kills_takes_no_damage_back() {
        let e = exchange(
            f(2, 2, KeywordSet::FIRST_STRIKE),
            f(2, 2, KeywordSet::EMPTY),
        );
        assert!(e.blocker_dies, "the first-striker did not kill");
        assert!(!e.attacker_dies, "the dead blocker still dealt its damage");
    }

    /// First strike that does *not* kill saves nobody.
    #[test]
    fn first_strike_that_does_not_kill_still_dies() {
        let e = exchange(
            f(2, 2, KeywordSet::FIRST_STRIKE),
            f(3, 3, KeywordSet::EMPTY),
        );
        assert!(e.attacker_dies && !e.blocker_dies);
    }

    /// Deathtouch makes one point lethal (CR 702.2b), and indestructible
    /// answers it (CR 702.12b).
    #[test]
    fn deathtouch_kills_anything_that_is_not_indestructible() {
        let e = exchange(f(1, 1, KeywordSet::DEATHTOUCH), f(6, 6, KeywordSet::EMPTY));
        assert!(e.blocker_dies, "deathtouch did not kill a 6/6");

        let e = exchange(
            f(1, 1, KeywordSet::DEATHTOUCH),
            f(6, 6, KeywordSet::INDESTRUCTIBLE),
        );
        assert!(!e.blocker_dies, "deathtouch killed an indestructible");
    }

    /// Damage already marked counts: a 4/4 with three on it dies to a 1/1.
    #[test]
    fn marked_damage_lowers_the_bar() {
        let hurt = Fighter {
            toughness: 4 - 3,
            ..f(4, 4, KeywordSet::EMPTY)
        };
        let e = exchange(f(1, 1, KeywordSet::EMPTY), hurt);
        assert!(e.blocker_dies, "a 4/4 with three damage survived a 1/1");
    }

    /// A chump block stops nothing a trampler was going to deal anyway.
    #[test]
    fn trample_goes_through_a_chump_block() {
        let attacker = f(5, 5, KeywordSet::TRAMPLE);
        assert_eq!(spillover(attacker, f(1, 1, KeywordSet::EMPTY)), 4);
        assert_eq!(
            spillover(f(5, 5, KeywordSet::EMPTY), f(1, 1, KeywordSet::EMPTY)),
            0
        );
    }

    /// The question's `obeying` blocks stand for the blockers they use
    /// (CR 509.1c), the seat's own choice for every other, and a menace
    /// attacker the seat left with one blocker — its partner was taken for
    /// a requirement — is not blocked at all (CR 702.111b).
    #[test]
    fn the_blocks_a_requirement_asks_for_replace_the_seats_own() {
        let id = |n| ObjectId::new(n, 0);
        let (dutiful, other, third) = (id(10), id(11), id(12));
        let (lure, menace, bear) = (id(1), id(2), id(3));
        let chosen = vec![(dutiful, bear), (other, menace), (third, menace)];
        assert_eq!(
            obey_block_rules(chosen.clone(), &[], |_| false),
            chosen,
            "no requirement leaves the choice alone"
        );
        let obeying = [(dutiful, lure), (third, lure)];
        assert_eq!(
            obey_block_rules(chosen, &obeying, |a| a == menace),
            vec![(dutiful, lure), (third, lure)],
            "the menace attacker left with one blocker goes unblocked"
        );
        let chosen = vec![(other, bear)];
        assert_eq!(
            obey_block_rules(chosen, &obeying, |a| a == menace),
            vec![(dutiful, lure), (third, lure), (other, bear)]
        );
    }
}
