//! One payment situation, read off the engine: the payments of the spell,
//! each one's afterstate as a vector no weight enters, and whether the
//! planner's own payment is dominated.
//!
//! The payments and what each leaves payable come from one walk of the taps
//! the engine offers (`baylee_train::mana4::explore`): a payment is a node
//! where the spell is castable and no smaller node is; another card stays
//! payable after it when some node casts that card out of the permanents the
//! payment left. The other cards are judged at the present moment, with the
//! spell not yet cast.
use std::collections::BTreeSet;
use std::time::Instant;

use baylee_client_core::manaplan::Plan;
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_core::mana::ManaCost;
use baylee_mana_net::options::{self, Outcome};
use baylee_core::types::TypeSet;
use baylee_engine::choice::{CastModeKind, LegalActions, PlayerAction};
use baylee_gamehost::Session;
use baylee_train::mana4::{
    self, Candidate, Demand, Exploration, Limits, Node, StaticInput, TapKind, classes, explore,
};
use baylee_train::netplay4::{Script4, ScriptAnswer4};
use baylee_view::{HandObject, PlayerView};

use super::agree;
use super::rollout;
use super::stats::Stats;

/// Nodes one situation's walk may keep.
const NODE_CAP: usize = 600;
/// Taps of one node.
const DEPTH_CAP: usize = 7;
/// Other cards, and abilities, a vector asks about.
const DEMAND_CAP: usize = 8;
/// Cards whose pairs a vector asks about.
const PAIR_CAP: usize = 5;

/// Every permanent the engine offers the seat a mana tap on.
pub(super) fn source_ids(view: &PlayerView, legal: &LegalActions) -> BTreeSet<ObjectId> {
    classes(view, legal)
        .into_iter()
        .flat_map(|class| class.members)
        .collect()
}

fn price_of(
    view: &PlayerView,
    legal: &LegalActions,
    hand: &HandObject,
) -> Option<(ManaCost, bool)> {
    let def = baylee_cards::by_index(hand.card.index)?;
    let face = def.faces.get(usize::from(hand.card.face))?;
    let printed = face.mana_cost;
    let variable = printed.has_variable();
    let printed = printed.with_x(u32::from(variable));
    Some((
        baylee_ai::spell_price(
            view,
            hand.id,
            Some(hand.card),
            legal,
            CastModeKind::Normal,
            printed,
        ),
        variable,
    ))
}

pub(super) const PART_NAMES: [&str; 8] = [
    "card",
    "ability",
    "pair",
    "creature",
    "life",
    "permanents",
    "taps",
    "priced",
];

/// What a vector asks about, fixed for one situation.
struct Asked {
    cards: Vec<ObjectId>,
    abilities: Vec<(ObjectId, u32)>,
    pairs: Vec<(ObjectId, ObjectId)>,
}

impl Asked {
    /// Which part component `index` of a vector belongs to.
    const fn part(&self, index: usize) -> usize {
        let cards = self.cards.len();
        let abilities = cards + self.abilities.len();
        let pairs = abilities + self.pairs.len();
        if index < cards {
            0
        } else if index < abilities {
            1
        } else if index < pairs {
            2
        } else {
            match index - pairs {
                0 | 1 => 3,
                2 => 4,
                3 => 5,
                4 => 6,
                _ => 7,
            }
        }
    }

    /// The afterstate of the payment `node`.
    fn vector(&self, walk: &Exploration, node: &Node) -> Vec<i32> {
        let (used, life, permanents) = (&node.used[..], node.life, node.permanents);
        let left = walk.left(used);
        let mut vector = Vec::new();
        for &card in &self.cards {
            vector.push(i32::from(walk.pays_card(card, &left)));
        }
        for &ability in &self.abilities {
            vector.push(i32::from(walk.pays_ability(ability, &left)));
        }
        for &(a, b) in &self.pairs {
            vector.push(i32::from(
                walk.pays_both(a, b, &left) || walk.pays_both(b, a, &left),
            ));
        }
        let creatures = walk
            .classes
            .iter()
            .zip(&left)
            .filter(|(class, _)| class.creature);
        vector.push(creatures.clone().map(|(_, &left)| i32::from(left)).sum());
        vector.push(
            creatures
                .map(|(class, &left)| class.power * i32::from(left))
                .sum(),
        );
        vector.push(life);
        vector.push(i32::try_from(permanents).unwrap_or(i32::MAX));
        vector.push(-used.iter().map(|&used| i32::from(used)).sum::<i32>());
        vector.push(-i32::from(node.priced));
        vector
    }
}

impl Asked {
    /// The afterstate vector of the payment `node` out of the static answer,
    /// in the layout of [`Self::vector`]. Life and permanents are changes.
    fn static_vector(&self, out: &Outcome, node: &Node) -> Vec<i32> {
        let mut vector = Vec::new();
        let demands = self.cards.len() + self.abilities.len();
        for demand in 0..demands {
            vector.push(i32::from(out.pay >> demand & 1 == 1));
        }
        for &(a, b) in &self.pairs {
            let at = |id| self.cards.iter().position(|&card| card == id);
            let bit = match (at(a), at(b)) {
                (Some(a), Some(b)) if a != b => {
                    let (a, b) = (a.min(b), a.max(b));
                    a < options::PAIR_DEMANDS
                        && b < options::PAIR_DEMANDS
                        && out.pair >> options::pair_index(a, b) & 1 == 1
                }
                _ => false,
            };
            vector.push(i32::from(bit));
        }
        vector.extend([out.creatures, out.power, out.life, out.permanents]);
        vector.push(-node.used.iter().map(|&used| i32::from(used)).sum::<i32>());
        vector.push(-i32::from(node.priced));
        vector
    }
}

/// Reads the same candidates through `baylee_mana_net::options` and tallies
/// where its bits differ from the walk's (`agree`).
#[allow(clippy::too_many_arguments, reason = "One situation's read-only pieces")]
fn compare_static(
    view: &PlayerView,
    legal: &LegalActions,
    asked: &Asked,
    walk: &Exploration,
    payments: &[&Node],
    planner: &Node,
    vectors: &[Vec<i32>],
    planner_vector: &[i32],
    stats: &mut Stats,
) -> Vec<Vec<i32>> {
    let started = Instant::now();
    let sources = baylee_ai::seat_mana_sources(view, legal);
    let mut costs: Vec<(ManaCost, Option<usize>)> = Vec::new();
    for id in &asked.cards {
        let cost = view
            .hand
            .iter()
            .find(|hand| hand.id == *id)
            .and_then(|hand| price_of(view, legal, hand))
            .map_or(ManaCost::ZERO, |(cost, _)| cost);
        costs.push((cost, None));
    }
    for &(id, index) in &asked.abilities {
        let cost = legal
            .unpaid_abilities
            .iter()
            .find(|(of, at, _)| (*of, *at) == (id, index))
            .map_or(ManaCost::ZERO, |(.., cost)| *cost);
        costs.push((cost, walk.class_of(id)));
    }
    let input = StaticInput::new(view, &sources, &walk.classes, &costs);
    let core = Instant::now();
    let nodes: Vec<&Node> = payments
        .iter()
        .copied()
        .chain(std::iter::once(planner))
        .collect();
    let outcomes: Vec<Outcome> = nodes.iter().map(|node| input.outcome(&node.used)).collect();
    let core_ns = core.elapsed();
    let stat: Vec<Vec<i32>> = nodes
        .iter()
        .zip(&outcomes)
        .map(|(node, out)| asked.static_vector(out, node))
        .collect();
    let total_ns = started.elapsed();
    let ns = |time: std::time::Duration| u32::try_from(time.as_nanos()).unwrap_or(u32::MAX);
    stats.static_ns.push(ns(total_ns));
    stats.core_ns.push(ns(core_ns));
    if input.unread > 0 {
        stats.bump("agree_unread");
    }
    // The walk's vectors with the seat's life and permanents as changes.
    let root = &walk.nodes[0];
    let pairs = asked.cards.len() + asked.abilities.len() + asked.pairs.len();
    let walk_vectors: Vec<Vec<i32>> = vectors
        .iter()
        .map(Vec::as_slice)
        .chain(std::iter::once(planner_vector))
        .map(|vector| {
            let mut vector = vector.to_vec();
            vector[pairs + 2] -= root.life;
            vector[pairs + 3] -= i32::try_from(root.permanents).unwrap_or(0);
            vector
        })
        .collect();
    let describe = |at: usize, index: usize, w: i32, s: i32| {
        let used: Vec<String> = walk
            .classes
            .iter()
            .zip(&nodes[at].used)
            .filter(|&(_, &used)| used > 0)
            .map(|(class, used)| format!("{used}x {}", class.name))
            .collect();
        let cards = asked.cards.len();
        let what = if index < cards {
            let id = asked.cards[index];
            format!(
                "card {} cost {:?}",
                view.hand
                    .iter()
                    .find(|hand| hand.id == id)
                    .map_or("?", |hand| hand.name.as_str()),
                costs[index].0
            )
        } else if index < cards + asked.abilities.len() {
            let (id, at) = asked.abilities[index - cards];
            format!(
                "ability {at} of {} cost {:?}",
                view.object(id).map_or("?", |o| &*o.name),
                costs[index].0
            )
        } else {
            PART_NAMES[asked.part(index)].to_owned()
        };
        let board: Vec<String> = walk
            .classes
            .iter()
            .map(|class| format!("{}x {}", class.members.len(), class.name))
            .collect();
        format!(
            "{what}: walk {w}, static {s}; after taps [{}]; board [{}]",
            used.join(", "),
            board.join(", ")
        )
    };
    agree::tally(
        stats,
        &PART_NAMES,
        &|index| asked.part(index),
        &walk_vectors,
        &stat,
        &describe,
    );
    stat
}

fn dominates(a: &[i32], b: &[i32]) -> bool {
    a.iter().zip(b).all(|(x, y)| x >= y) && a.iter().zip(b).any(|(x, y)| x > y)
}

/// The planner's payment as the table takes it: the answers up to the cast,
/// and the node they reach. `None` when the table does not then offer the
/// cast.
fn planner_node(
    session: &Session,
    view: &PlayerView,
    player: PlayerId,
    card: ObjectId,
    plan: &Plan,
    walk: &Exploration,
    seed: u64,
) -> Result<Node, String> {
    let mut fork = session
        .fork_for(player, baylee_engine::engine::DeckKnowledge::Known, seed)
        .map_err(|_| "no fork".to_owned())?;
    let (first, mut script) = Script4::begin(view, plan, PlayerAction::CastSpell { card })
        .ok_or("the plan has no first tap")?;
    let mut actions = vec![first.clone()];
    fork.act_slice(player, first, 0)
        .map_err(|_| "the first tap was refused".to_owned())?;
    for _ in 0..128 {
        let (pending, seen) = fork
            .view_for_with_context(player)
            .ok_or("the seat is not asked")?;
        match script.next(&seen, &pending) {
            ScriptAnswer4::Tap(action) | ScriptAnswer4::Color(action) => {
                fork.act_slice(player, action.clone(), 0)
                    .map_err(|_| format!("refused: {action:?}"))?;
                actions.push(action);
            }
            ScriptAnswer4::Then(_) => {
                let mut used = vec![0_u16; walk.classes.len()];
                let mut priced = 0;
                for action in &actions {
                    let Some((source, tap)) = TapKind::of_action(action) else {
                        continue;
                    };
                    let class = walk.class_of(source).ok_or("a tap outside the classes")?;
                    used[class] += 1;
                    priced += u16::from(walk.classes[class].priced.contains(&tap));
                }
                let actor = seen.decision_player.unwrap_or(seen.seat);
                return Ok(Node {
                    edges: Vec::new(),
                    actions,
                    used,
                    priced,
                    castable: BTreeSet::new(),
                    abilities: BTreeSet::new(),
                    life: seen.seat(actor).map_or(0, |seat| seat.life),
                    permanents: seen
                        .battlefield
                        .iter()
                        .filter(|object| object.controller == actor)
                        .count(),
                });
            }
            answer => {
                let pool = seen
                    .seat(seen.decision_player.unwrap_or(seen.seat))
                    .map(|seat| seat.mana_pool);
                let mut asked = format!("{pending:?}");
                asked.truncate(
                    asked
                        .char_indices()
                        .nth(160)
                        .map_or(asked.len(), |(at, _)| at),
                );
                return Err(format!(
                    "{answer:?} after {} of {} taps, pool {pool:?}, asked {asked}",
                    actions.len(),
                    plan.steps.len()
                ));
            }
        }
    }
    Err("no end in 128 answers".to_owned())
}

/// Analyses the situation at `view` where the seat went on to cast `card`.
/// With `roll`, plays the planner's payment and that many alternatives out
/// in so many worlds. Returns whether it was played out.
#[allow(
    clippy::too_many_lines,
    reason = "One situation read top to bottom: price, walk, payments, vectors, tallies"
)]
pub(super) fn analyse(
    session: &Session,
    view: &PlayerView,
    legal: &LegalActions,
    card: ObjectId,
    roll: Option<(usize, usize)>,
    stats: &mut Stats,
) -> bool {
    let actor = view.decision_player.unwrap_or(view.seat);
    let player = PlayerId::new(actor.get());
    let Some(hand) = view.hand.iter().find(|hand| hand.id == card) else {
        stats.bump("skip_not_cast_from_hand");
        return false;
    };
    let Some((price, variable)) = price_of(view, legal, hand) else {
        stats.bump("skip_no_card_definition");
        return false;
    };
    if variable {
        stats.bump("skip_x_cost");
        return false;
    }
    let Some(pool) = view.seat(actor).map(|seat| seat.mana_pool) else {
        return false;
    };
    let Some(plan) =
        baylee_ai::plan_for_spell(&price, &pool, view, legal, card, CastModeKind::Normal)
            .filter(|plan| !plan.steps.is_empty())
    else {
        stats.bump("skip_planner_has_no_taps");
        return false;
    };
    stats.bump("analysed");

    let started = Instant::now();
    let seed = session.snapshot_hash() ^ 0x6d61_6e61_5f6d_3130;
    let wanted: BTreeSet<ObjectId> = legal
        .castable
        .iter()
        .chain(&legal.payable)
        .copied()
        .filter(|id| view.hand.iter().any(|hand| hand.id == *id))
        .chain([card])
        .collect();
    let deepest = view
        .hand
        .iter()
        .filter(|hand| wanted.contains(&hand.id))
        .map(|hand| hand.mana_value as usize)
        .max()
        .unwrap_or(0)
        .max(plan.steps.len());
    let limits = Limits {
        nodes: NODE_CAP,
        depth: (deepest + 1).min(DEPTH_CAP),
    };
    let Some(walk) = explore(session, player, seed, limits, &|node| {
        wanted.is_subset(&node.castable)
    }) else {
        let refused = session
            .fork_for(player, baylee_engine::engine::DeckKnowledge::Known, seed)
            .is_err();
        stats.bump(if refused {
            "skip_fork_refused"
        } else {
            "skip_seat_not_at_priority_in_fork"
        });
        return false;
    };
    stats.sum("walk_seconds", started.elapsed().as_secs_f64());
    stats.sum_count("walk_nodes", walk.nodes.len());
    stats.sum_count("walk_forks", walk.forks);
    stats.sum_count("classes", walk.classes.len());
    if walk.classes.len() > 32 {
        stats.bump("classes_over_32");
    }
    if walk.cut {
        stats.bump("skip_walk_cut");
        return false;
    }
    stats.bump("walked");

    // Payments: the smallest nodes that cast the spell.
    let casting: Vec<&Node> = walk
        .nodes
        .iter()
        .filter(|node| node.castable.contains(&card))
        .collect();
    let payments: Vec<&Node> = casting
        .iter()
        .copied()
        .filter(|node| {
            !casting.iter().any(|other| {
                other.used != node.used && other.used.iter().zip(&node.used).all(|(a, b)| a <= b)
            })
        })
        .collect();
    if payments.is_empty() {
        stats.bump("skip_engine_has_no_payment");
        return false;
    }
    if payments.iter().any(|node| node.edges.is_empty()) {
        stats.bump("skip_nothing_to_tap");
        return false;
    }
    let planner = match planner_node(session, view, player, card, &plan, &walk, seed) {
        Ok(planner) => planner,
        Err(why) => {
            stats.bump("planner_plan_not_castable");
            let pool_before = view.seat(actor).map(|seat| seat.mana_pool);
            let taps: Vec<String> = plan
                .steps
                .iter()
                .map(|step| {
                    view.object(step.source)
                        .map_or_else(String::new, |o| o.name.to_string())
                })
                .collect();
            stats.example(format!(
            "NOT CASTABLE after the planner's taps: turn {} {:?}, {} for {price:?}, taps [{}], pool before {pool_before:?}: {why}",
            view.turn,
            view.phase,
            hand.name,
            taps.join(", ")
        ));
            return false;
        }
    };

    let cards: Vec<ObjectId> = wanted
        .iter()
        .copied()
        .filter(|id| *id != card)
        .take(DEMAND_CAP)
        .collect();
    let abilities: Vec<(ObjectId, u32)> = walk
        .nodes
        .iter()
        .flat_map(|node| node.abilities.iter().copied())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .take(DEMAND_CAP)
        .collect();
    let pairs: Vec<(ObjectId, ObjectId)> = cards
        .iter()
        .take(PAIR_CAP)
        .enumerate()
        .flat_map(|(at, &a)| {
            cards
                .iter()
                .take(PAIR_CAP)
                .skip(at + 1)
                .map(move |&b| (a, b))
        })
        .collect();
    let asked = Asked {
        cards,
        abilities,
        pairs,
    };
    let vectors: Vec<Vec<i32>> = payments
        .iter()
        .map(|node| asked.vector(&walk, node))
        .collect();
    let planner_vector = asked.vector(&walk, &planner);
    stats.sum("label_seconds", started.elapsed().as_secs_f64());
    // One static vector per payment, then the planner's.
    let static_vectors = compare_static(
        view, legal, &asked, &walk, &payments, &planner, &vectors, &planner_vector, stats,
    );

    let bucket = match payments.len() {
        1 => "1",
        2 => "2",
        3..=4 => "3-4",
        5..=8 => "5-8",
        9..=16 => "9-16",
        17..=63 => "17-63",
        _ => "64+",
    };
    stats.bump(&format!("payments_{bucket}"));
    let distinct: BTreeSet<&Vec<i32>> = vectors.iter().collect();
    // The row: demands in the vector's order, the planner's payment and
    // the front first among the candidates.
    let emit = |stats: &mut Stats| {
        let mut demands = vec![Demand {
            kind: 1,
            cost: Some(price),
            mana_value: hand.mana_value,
            types: hand.types,
            class: None,
        }];
        for id in &asked.cards {
            let other = view.hand.iter().find(|other| other.id == *id);
            demands.push(Demand {
                kind: 2,
                cost: other
                    .and_then(|other| price_of(view, legal, other))
                    .map(|(cost, _)| cost),
                mana_value: other.map_or(0, |other| other.mana_value),
                types: other.map_or(TypeSet::EMPTY, |other| other.types),
                class: None,
            });
        }
        for &(id, index) in &asked.abilities {
            demands.push(Demand {
                kind: 3,
                cost: legal
                    .unpaid_abilities
                    .iter()
                    .find(|(of, at, _)| (*of, *at) == (id, index))
                    .map(|(.., cost)| *cost),
                mana_value: 0,
                types: TypeSet::EMPTY,
                class: walk.class_of(id),
            });
        }
        let root = &walk.nodes[0];
        let candidate = |node: &Node, vector: &[i32], delta: Option<(i32, i32)>| {
            let singles = asked.cards.len() + asked.abilities.len();
            let pairs = singles + asked.pairs.len();
            let payable = vector[..singles]
                .iter()
                .enumerate()
                .filter(|&(slot, &bit)| bit > 0 && slot + 1 < mana4::DEMANDS)
                .fold(0_u16, |mask, (slot, _)| mask | 1 << (slot + 1));
            let dominated = vectors.iter().any(|other| dominates(other, vector));
            Candidate {
                used: node.used.clone(),
                priced: node.priced,
                flags: if dominated {
                    mana4::FLAG_DOMINATED
                } else {
                    mana4::FLAG_FRONT
                } | if node.used == planner.used && node.priced == planner.priced {
                    mana4::FLAG_PLANNER
                } else {
                    0
                },
                payable,
                pairs: vector[singles..pairs]
                    .iter()
                    .map(|&bit| bit.unsigned_abs())
                    .sum(),
                creatures: (vector[pairs], vector[pairs + 1]),
                delta: delta.unwrap_or((
                    node.life - root.life,
                    i32::try_from(node.permanents).unwrap_or(0)
                        - i32::try_from(root.permanents).unwrap_or(0),
                )),
            }
        };
        // Each candidate twice: as the walk reads it, and with the option fields
        // out of the static function (`mana-v2-p2b`), the labels the walk's.
        let singles = asked.cards.len() + asked.abilities.len();
        let pairs = singles + asked.pairs.len();
        let static_last = static_vectors.len() - 1;
        let mut candidates: Vec<(Candidate, Candidate)> = Vec::new();
        for (node, vector, stat) in std::iter::once((&planner, &planner_vector, &static_vectors[static_last]))
            .chain(
                payments
                    .iter()
                    .copied()
                    .zip(&vectors)
                    .zip(&static_vectors)
                    .map(|((node, vector), stat)| (node, vector, stat)),
            )
        {
            // A candidate is which permanents are tapped. Payments that tap
            // the same ones for other colours are one candidate, and it is
            // as good as the best of them: the colours are the payer's to
            // choose once the permanents are.
            let walked = candidate(node, vector, None);
            let mut statik = candidate(node, stat, Some((stat[pairs + 2], stat[pairs + 3])));
            statik.flags = walked.flags;
            let next = (walked, statik);
            match candidates
                .iter_mut()
                .find(|c| (&c.0.used, c.0.priced) == (&next.0.used, next.0.priced))
            {
                Some(twin) => {
                    if twin.0.flags & mana4::FLAG_DOMINATED != 0
                        && next.0.flags & mana4::FLAG_FRONT != 0
                    {
                        *twin = next;
                    }
                }
                None => candidates.push(next),
            }
        }
        candidates[0].0.flags |= mana4::FLAG_PLANNER;
        candidates[0].1.flags |= mana4::FLAG_PLANNER;
        candidates[1..].sort_by_key(|c| c.0.flags & mana4::FLAG_DOMINATED);
        let (candidates, static_candidates): (Vec<Candidate>, Vec<Candidate>) =
            candidates.into_iter().unzip();
        if candidates.len() > mana4::CANDIDATES {
            stats.bump("row_candidates_cut");
        }
        if demands.len() > mana4::DEMANDS {
            stats.bump("row_demands_cut");
        }
        let context = mana4::context(view, walk.classes.len(), demands.len(), candidates.len());
        match (
            mana4::row(&walk.classes, &demands, context, &candidates),
            mana4::row(&walk.classes, &demands, context, &static_candidates),
        ) {
            (Some(row), Some(static_row)) => {
                stats.rows.extend_from_slice(&row);
                stats.static_rows.extend_from_slice(&static_row);
                stats.row_seats.push(actor.get());
                stats.bump("rows");
            }
            _ => stats.bump("row_classes_over_32"),
        }
    };
    if distinct.len() < 2 {
        stats.bump("trivial");
        // One trivial situation in ten is kept, so a net also sees them.
        if stats.emit && seed % 10 == 0 {
            emit(stats);
        }
        return false;
    }
    // The row this situation is written as, where it is written.
    let rows_before = stats.rows.len();
    if stats.emit {
        emit(stats);
    }
    let row_in_game = (stats.rows.len() > rows_before).then_some(rows_before / mana4::ROW_BYTES);
    stats.bump("nontrivial");
    let front: Vec<usize> = (0..payments.len())
        .filter(|&at| !vectors.iter().any(|other| dominates(other, &vectors[at])))
        .collect();
    let front_vectors: BTreeSet<&Vec<i32>> = front.iter().map(|&at| &vectors[at]).collect();
    if front_vectors.len() > 1 {
        stats.bump("pareto_front_over_1");
    }
    if !payments.iter().any(|node| node.used == planner.used) {
        stats.bump("planner_not_a_smallest_payment");
    }
    let dominators: Vec<usize> = (0..payments.len())
        .filter(|&at| dominates(&vectors[at], &planner_vector))
        .collect();
    if let Some(&best) = dominators.first() {
        stats.bump("planner_dominated");
        let mut gained = [false; 8];
        for (index, (a, b)) in vectors[best].iter().zip(&planner_vector).enumerate() {
            if a > b {
                gained[asked.part(index)] = true;
            }
        }
        // Where only abilities are gained: is the planner tapping the
        // ability's own permanent, and below its free-utility tier?
        if gained[1] && gained.iter().filter(|&&gained| gained).count() == 1 {
            stats.bump("planner_dominated_by_ability_alone");
            let sources = baylee_ai::seat_mana_sources(view, legal);
            let own_tapped = asked.abilities.iter().enumerate().any(|(at, &(id, _))| {
                let index = asked.cards.len() + at;
                vectors[best][index] > planner_vector[index]
                    && walk
                        .class_of(id)
                        .is_some_and(|class| planner.used[class] > 0)
                    && sources.iter().any(|s| s.id == id && s.preserve < 10_000)
            });
            if own_tapped {
                stats.bump("planner_dominated_by_ability_alone_own_source_below_free_tier");
            }
        }
        for (name, gained) in PART_NAMES.iter().zip(gained) {
            if gained {
                stats.bump(&format!("planner_dominated_gain_{name}"));
            }
        }
        let taps = |used: &[u16]| -> String {
            walk.classes
                .iter()
                .zip(used)
                .filter(|&(_, &used)| used > 0)
                .map(|(class, used)| format!("{used}x {}", class.name))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let name = |id: ObjectId| -> String {
            view.hand
                .iter()
                .find(|hand| hand.id == id)
                .map(|hand| hand.name.clone())
                .or_else(|| view.object(id).map(|object| object.name.to_string()))
                .unwrap_or_default()
        };
        let kept: Vec<String> = vectors[best]
            .iter()
            .zip(&planner_vector)
            .enumerate()
            .filter(|(_, (a, b))| a > b)
            .map(|(index, _)| {
                let cards = asked.cards.len();
                let abilities = cards + asked.abilities.len();
                if index < cards {
                    format!("card {}", name(asked.cards[index]))
                } else if index < abilities {
                    let (id, at) = asked.abilities[index - cards];
                    format!("ability {at} of {}", name(id))
                } else {
                    PART_NAMES[asked.part(index)].to_owned()
                }
            })
            .collect();
        if stats.emit {
            stats.catalogue.push(serde_json::json!({
                "input": stats.at.0, "seat": stats.at.1, "turn": view.turn,
                "row": row_in_game,
                "spell": hand.name, "cost": format!("{price:?}"),
                "planner_taps": taps(&planner.used),
                "better_taps": taps(&payments[best].used),
                "keeps": kept,
                "parts": PART_NAMES.iter().zip(gained).filter(|(_, gained)| *gained)
                    .map(|(name, _)| *name).collect::<Vec<_>>(),
            }));
        }
        stats.example(format!(
            "turn {} {:?}, casting {} for {price:?}: planner taps [{}], better [{}], keeps: {}",
            view.turn,
            view.phase,
            hand.name,
            taps(&planner.used),
            taps(&payments[best].used),
            kept.join("; ")
        ));
    }

    let Some((alternatives, worlds)) = roll else {
        return false;
    };
    // Dominators first, then the rest of the front with another vector.
    let mut chosen: Vec<(usize, bool)> = Vec::new();
    let mut seen: BTreeSet<&Vec<i32>> = BTreeSet::from([&planner_vector]);
    for &at in &dominators {
        if seen.insert(&vectors[at]) {
            chosen.push((at, true));
        }
    }
    for &at in &front {
        if seen.insert(&vectors[at]) {
            chosen.push((at, false));
        }
    }
    chosen.truncate(alternatives);
    let plans: Vec<(&[PlayerAction], bool)> = chosen
        .iter()
        .map(|&(at, dominating)| (payments[at].actions.as_slice(), dominating))
        .collect();
    rollout::paired(
        &rollout::At {
            session,
            player,
            card,
        },
        &planner.actions,
        &plans,
        worlds,
        stats,
    );
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dominance_needs_no_loss_and_one_gain() {
        assert!(dominates(&[1, 0, 2], &[1, 0, 1]));
        assert!(!dominates(&[1, 0, 2], &[1, 0, 2]));
        assert!(!dominates(&[2, 0, 0], &[1, 0, 1]));
    }

    #[test]
    fn a_vector_component_knows_its_part() {
        let id = |slot| ObjectId::new(slot, 0);
        let asked = Asked {
            cards: vec![id(1), id(2)],
            abilities: vec![(id(3), 0)],
            pairs: vec![(id(1), id(2))],
        };
        let parts: Vec<usize> = (0..10).map(|index| asked.part(index)).collect();
        assert_eq!(parts, vec![0, 0, 1, 2, 3, 3, 4, 5, 6, 7]);
    }
}
