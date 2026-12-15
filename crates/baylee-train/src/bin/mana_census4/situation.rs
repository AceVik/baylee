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
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

use baylee_client_core::manaplan::Plan;
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_core::mana::ManaCost;
use baylee_core::types::TypeSet;
use baylee_engine::choice::{CastModeKind, LegalActions, PlayerAction, Spend};
use baylee_gamehost::Session;
use baylee_mana_net::options::{self, Outcome};
use baylee_train::mana4::{
    self, Demand, DemandSpec, Exploration, Facts, Features, Limits, Node, StaticInput, TapKind,
    classes, explore,
};
use baylee_train::netplay4::{Script4, ScriptAnswer4};
use baylee_view::PlayerView;

use baylee_ai::mana::{card_spec, price_of};

use super::agree;
use super::labels3;
use super::rollout;
use super::stats::Stats;

/// Nodes one situation's walk may keep.
const NODE_CAP: usize = 600;
/// Taps of one node.
const DEPTH_CAP: usize = 7;
/// Other cards, and abilities, a vector asks about.
const DEMAND_CAP: usize = 8;
/// Cards whose pairs a vector asks about (`baylee_mana_net::shape2::PAIR_CARDS`).
const PAIR_CAP: usize = 8;

/// The net each situation's row is also given to, timed (`--net`).
static NET: std::sync::OnceLock<baylee_mana_net::net2::Net> = std::sync::OnceLock::new();

/// Gives every situation's row to `net`, timing the static path, the row and the pick.
pub(super) fn set_net(net: baylee_mana_net::net2::Net) {
    let _ = NET.set(net);
}

/// The model the client's path is asked with (`--runtime`): `Some(None)` is
/// the built-in one.
static RUNTIME: std::sync::OnceLock<Option<Vec<u8>>> = std::sync::OnceLock::new();

/// Asks the client's own path about every situation too.
pub(super) fn set_runtime(model: Option<Vec<u8>>) {
    let _ = RUNTIME.set(model);
}

thread_local! {
    /// This thread's engine, as a client or a house seat holds one.
    static ENGINE: std::cell::RefCell<Option<baylee_ai::mana::Engine>> =
        const { std::cell::RefCell::new(None) };
}

/// The client's path on the situation `row` was made of: its time, and how
/// what it read and picked compares with the census's row. Where the two
/// differ is the gap between what the net was trained on and what it is
/// served (`docs`: the walk's prices and payments against the static ones).
fn runtime_probe(
    view: &PlayerView,
    legal: &LegalActions,
    card: ObjectId,
    price: &ManaCost,
    format: u8,
    row: &[u8],
    census_asked: &[(ObjectId, u32)],
    stats: &mut Stats,
) {
    use baylee_mana_net::shape2::{OFFSETS, at};
    let Some(model) = RUNTIME.get() else {
        return;
    };
    let ns = |time: std::time::Duration| u32::try_from(time.as_nanos()).unwrap_or(u32::MAX);
    let actor = view.decision_player.unwrap_or(view.seat);
    let Some(pool) = view.seat(actor).map(|seat| seat.mana_pool) else {
        return;
    };
    ENGINE.with_borrow_mut(|slot| {
        let engine = slot.get_or_insert_with(|| match model {
            Some(bytes) => {
                baylee_ai::mana::Engine::with(baylee_mana_net::model::Model::unverified(bytes))
            }
            None => baylee_ai::mana::Engine::embedded(),
        });
        let planned = Instant::now();
        let plan = baylee_ai::plan_for_spell(price, &pool, view, legal, card, CastModeKind::Normal);
        stats.planner_ns.push(ns(planned.elapsed()));
        let Some(plan) = plan else {
            return;
        };
        let question = baylee_ai::mana::Question {
            view,
            legal,
            spell: card,
            way: CastModeKind::Normal,
            cost: price,
            format: Some(format),
        };
        let started = Instant::now();
        let assessed = engine.assess(&question, &plan);
        stats.runtime_ns.push(ns(started.elapsed()));
        if let Err(why) = assessed {
            stats.bump(&format!("runtime_outside_{}", why.name()));
            return;
        }
        stats.bump("runtime_assessed");
        let read = engine.assessment();
        if read.reference {
            stats.bump("runtime_on_reference_options");
        }
        let mut own = vec![0_u8; baylee_mana_net::shape2::ROW_BYTES];
        for (slot, token) in &read.classes {
            own[OFFSETS[0] + usize::from(*slot) * token.len()..][..token.len()]
                .copy_from_slice(token);
        }
        for (slot, token) in &read.demands {
            own[OFFSETS[1] + usize::from(*slot) * token.len()..][..token.len()]
                .copy_from_slice(token);
        }
        own[OFFSETS[2]..OFFSETS[3]].copy_from_slice(&read.context);
        let inputs: Vec<_> = read
            .candidates
            .iter()
            .map(baylee_ai::mana::input_bytes)
            .collect();
        let theirs: Vec<&[u8]> = baylee_mana_net::shape2::candidates_of(row)
            .map(|candidate| &candidate[..baylee_ai::mana::INPUT_BYTES])
            .collect();
        let same_classes = own[..OFFSETS[1]] == row[..OFFSETS[1]];
        let same_demands = own[OFFSETS[1]..OFFSETS[2]] == row[OFFSETS[1]..OFFSETS[2]];
        // The context counts the candidates; apart from that byte it is the
        // seat and the table.
        let same_context = own[OFFSETS[2]..OFFSETS[3]] == row[OFFSETS[2]..OFFSETS[3]];
        let mut a: Vec<&[u8]> = inputs.iter().map(|bytes| &bytes[..]).collect();
        let mut b = theirs.clone();
        a.sort_unstable();
        b.sort_unstable();
        let same_candidates = a == b;
        // The same payments by their taps alone, whatever each was said to cost.
        let taps = |list: &[&[u8]]| -> BTreeSet<Vec<u8>> {
            list.iter()
                .map(|bytes| bytes[..=at::PRICED].to_vec())
                .collect()
        };
        let same_payments = taps(&a) == taps(&b);
        for (name, same) in [
            ("runtime_same_classes", same_classes),
            ("runtime_same_demands", same_demands),
            ("runtime_same_context", same_context),
            ("runtime_same_payments", same_payments),
            ("runtime_same_candidates", same_candidates),
            (
                "runtime_same_row",
                same_classes && same_demands && same_context && same_candidates,
            ),
        ] {
            if same {
                stats.bump(name);
            }
        }
        if std::env::var_os("MANA_RUNTIME_DIAG").is_some()
            && !(same_classes && same_demands && same_context && same_candidates)
        {
            let names: Vec<String> = baylee_ai::mana::classes(view, legal)
                .iter()
                .map(|class| class.name.clone())
                .collect();
            eprintln!(
                "RUNTIME_CLASSES {} spell {} turn {} {:?}",
                names.join(" | "),
                view.hand
                    .iter()
                    .find(|hand| hand.id == card)
                    .map_or("?", |hand| &*hand.name),
                view.turn,
                view.phase
            );
            let nm = |id: ObjectId| {
                view.object(id)
                    .map_or_else(|| format!("{id:?}"), |o| o.name.to_string())
            };
            let legal_abilities: Vec<String> = legal
                .abilities
                .iter()
                .map(|&(id, i)| format!("{}#{i}", nm(id)))
                .collect();
            let unpaid: Vec<String> = legal
                .unpaid_abilities
                .iter()
                .map(|(id, i, cost)| format!("{}#{i}:{cost:?}", nm(*id)))
                .collect();
            eprintln!(
                "RUNTIME_ASKED client {:?} census {:?}",
                read.asked
                    .iter()
                    .map(|&(id, i)| format!("{}#{i}", nm(id)))
                    .collect::<Vec<_>>(),
                census_asked
                    .iter()
                    .map(|&(id, i)| format!("{}#{i}", nm(id)))
                    .collect::<Vec<_>>()
            );
            eprintln!(
                "RUNTIME_ABILITIES legal [{}] unpaid [{}] castable {:?} payable {:?} hand {:?}",
                legal_abilities.join(", "),
                unpaid.join(", "),
                legal.castable.iter().map(|&id| nm(id)).collect::<Vec<_>>(),
                legal.payable.iter().map(|&id| nm(id)).collect::<Vec<_>>(),
                view.hand
                    .iter()
                    .map(|h| h.name.to_string())
                    .collect::<Vec<_>>()
            );
            diagnose_row(&own, row, &a, &b, same_demands, same_context);
        }
        if a.len() != b.len() {
            stats.bump(if a.len() > b.len() {
                "runtime_more_candidates"
            } else {
                "runtime_fewer_candidates"
            });
        }
        // The pick on the census's row against the pick on the client's.
        if let Some(net) = NET.get()
            && let Some((pick, _)) = net.row_pick(row)
            && let Some(theirs) = theirs.get(pick)
        {
            let ours = &inputs[read.pick];
            if theirs[..=at::PRICED] == ours[..=at::PRICED] {
                stats.bump("runtime_same_pick");
            } else {
                stats.bump("runtime_other_pick");
                if std::env::var_os("MANA_RUNTIME_DIAG").is_some() {
                    eprintln!(
                        "RUNTIME_OTHERPICK spell {} turn {}",
                        view.hand
                            .iter()
                            .find(|hand| hand.id == card)
                            .map_or("?", |hand| &*hand.name),
                        view.turn
                    );
                }
            }
        }
        if read.disagrees() {
            stats.bump("runtime_net_disagrees_with_planner");
        }
        // The whole decision, as a seat that plays the net's pick makes it:
        // its time, and whether the planner turns the pick into taps.
        let started = Instant::now();
        let before = engine.ledger().counts().played_net;
        let again =
            baylee_ai::plan_for_spell(price, &pool, view, legal, card, CastModeKind::Normal);
        let played = engine.decide(
            baylee_ai::mana::Payment::Net,
            &question,
            again,
            &mut |admit| {
                baylee_ai::plan_for_spell_among(
                    price,
                    &pool,
                    view,
                    legal,
                    card,
                    CastModeKind::Normal,
                    admit,
                )
            },
        );
        stats.decide_ns.push(ns(started.elapsed()));
        let read = engine.assessment();
        if read.disagrees() {
            stats.bump(if engine.ledger().counts().played_net > before {
                "runtime_pick_realised"
            } else {
                "runtime_pick_unrealised"
            });
        }
        std::hint::black_box(played);
        // Keep the ledger small over a long census.
        let _ = engine.ledger().take_samples(usize::MAX, usize::MAX);
    });
}

/// Whether the walk tries the taps in class order alone (`MANA_LEGACY_ORDER=1`),
/// as the walks of P2 and P2b did.
fn legacy_order() -> bool {
    static LEGACY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *LEGACY.get_or_init(|| std::env::var_os("MANA_LEGACY_ORDER").is_some_and(|v| v == "1"))
}

/// Every permanent the engine offers the seat a mana tap on.
pub(super) fn source_ids(view: &PlayerView, legal: &LegalActions) -> BTreeSet<ObjectId> {
    classes(view, legal)
        .into_iter()
        .flat_map(|class| class.members)
        .collect()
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
pub(super) struct Asked {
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
    pub(super) fn vector(&self, walk: &Exploration, node: &Node) -> Vec<i32> {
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

/// The readings of the static input the census compares: the base (what P2
/// measured), each richer field alone, all of them, and all but each one.
fn variants() -> Vec<(String, Features)> {
    let mut out = vec![("base".to_owned(), Features::BASE)];
    for (at, name) in Features::NAMES.iter().enumerate() {
        out.push((format!("only_{name}"), Features(1 << at)));
    }
    out.push(("all".to_owned(), Features::ALL));
    for (at, name) in Features::NAMES.iter().enumerate() {
        out.push((
            format!("all_but_{name}"),
            Features(Features::ALL.0 & !(1 << at)),
        ));
    }
    out
}

/// The names of [`variants`], for the report.
pub(super) fn variant_names() -> Vec<String> {
    variants().into_iter().map(|(name, _)| name).collect()
}

/// The life and permanents one tap of each kind changes, per class, as the
/// node with that one tap shows (the best of its colour answers).
fn tap_prices(walk: &Exploration) -> Vec<BTreeMap<TapKind, (i32, i32)>> {
    let root = &walk.nodes[0];
    let mut prices: Vec<BTreeMap<TapKind, (i32, i32)>> = vec![BTreeMap::new(); walk.classes.len()];
    for node in walk.nodes.iter().filter(|node| node.edges.len() == 1) {
        let price = (
            node.life - root.life,
            i32::try_from(node.permanents).unwrap_or(0)
                - i32::try_from(root.permanents).unwrap_or(0),
        );
        let slot = prices[node.edges[0].class]
            .entry(node.edges[0].tap)
            .or_insert(price);
        *slot = (slot.0.max(price.0), slot.1.max(price.1));
    }
    prices
}

/// What the engine says about each demand now, for the static input.
fn demand_specs(
    view: &PlayerView,
    legal: &LegalActions,
    asked: &Asked,
    walk: &Exploration,
) -> Vec<DemandSpec> {
    let mut specs: Vec<DemandSpec> = asked
        .cards
        .iter()
        .map(|&id| card_spec(view, legal, id))
        .collect();
    for &(id, index) in &asked.abilities {
        let cost = legal
            .unpaid_abilities
            .iter()
            .find(|(of, at, _)| (*of, *at) == (id, index))
            .map_or(ManaCost::ZERO, |(.., cost)| *cost);
        specs.push(DemandSpec {
            cost,
            cost_x0: cost,
            own: walk.class_of(id),
            spend: Some(Spend::Activate(id)),
            alternatives: Vec::new(),
            only_alternatives: false,
        });
    }
    specs
}

/// What the features of a walk class say, for a reader of the residuals.
fn class_flags(class: &mana4::Class) -> String {
    let f = &class.features;
    let mut flags = Vec::new();
    for (at, name) in [
        (17, "converter"),
        (16, "dear_mode"),
        (18, "restricted"),
        (13, "bundle"),
        (14, "snow"),
        (15, "priced"),
        (19, "bonus"),
        (23, "summoning_sick"),
    ] {
        if f[at] > 0 {
            flags.push(name);
        }
    }
    if f[12] > 1 {
        flags.push("amount_over_1");
    }
    if f[21] > 0 {
        flags.push("has_ability");
    }
    flags.join("+")
}

/// For every card and ability bit the static input gets wrong, asks the walk
/// what it knows: where the static input says payable and the walk does not,
/// whether the walk ever tried the taps the static witness uses and what the
/// engine said there; where the walk says payable and the static input does
/// not, which kinds of permanent the walk's witness taps. Counters
/// `diag_...` carry the answers.
fn diagnose(
    stats: &mut Stats,
    asked: &Asked,
    walk: &Exploration,
    nodes: &[&Node],
    walk_vectors: &[Vec<i32>],
    all: &[Vec<i32>],
    input: &StaticInput,
) {
    let demands = asked.cards.len() + asked.abilities.len();
    let cards = asked.cards.len();
    for (c, node) in nodes.iter().enumerate() {
        for index in 0..demands {
            let (w, s) = (walk_vectors[c][index], all[c][index]);
            if w == s {
                continue;
            }
            let kind = if index < cards { "card" } else { "ability" };
            let left = walk.left(&node.used);
            let offered = |n: &Node| {
                if index < cards {
                    n.castable.contains(&asked.cards[index])
                } else {
                    n.abilities.contains(&asked.abilities[index - cards])
                }
            };
            if s > w {
                // The smallest sets of the remaining permanents the static
                // input pays with.
                let total: usize = left.iter().map(|&n| usize::from(n)).sum();
                let mut witness: Option<Vec<u16>> = None;
                let mut tried = 0_usize;
                'size: for size in 0..=total.min(DEPTH_CAP) {
                    let mut pick = vec![0_u16; left.len()];
                    let mut stack: Vec<(usize, usize)> = vec![(0, size)];
                    // Every way of taking `size` permanents out of `left`.
                    fn deal(
                        at: usize,
                        rest: usize,
                        left: &[u16],
                        pick: &mut Vec<u16>,
                        visit: &mut dyn FnMut(&[u16]) -> bool,
                    ) -> bool {
                        if at == left.len() {
                            return rest == 0 && visit(pick);
                        }
                        for n in 0..=usize::from(left[at]).min(rest) {
                            pick[at] = u16::try_from(n).unwrap_or(0);
                            if deal(at + 1, rest - n, left, pick, visit) {
                                return true;
                            }
                        }
                        pick[at] = 0;
                        false
                    }
                    stack.clear();
                    let mut found = false;
                    let mut visit = |pick: &[u16]| {
                        tried += 1;
                        if tried > 4000 {
                            return true;
                        }
                        // The static input pays out of what `pick` leaves
                        // of the whole board.
                        let used: Vec<u16> = walk
                            .classes
                            .iter()
                            .zip(pick)
                            .map(|(class, &p)| {
                                u16::try_from(class.members.len())
                                    .unwrap_or(0)
                                    .saturating_sub(p)
                            })
                            .collect();
                        if input.outcome(&used, node.priced).pay >> index & 1 == 1 {
                            witness = Some(pick.to_vec());
                            found = true;
                            return true;
                        }
                        false
                    };
                    deal(0, size, &left, &mut pick, &mut visit);
                    if found {
                        break 'size;
                    }
                    if tried > 4000 {
                        break;
                    }
                }
                let Some(witness) = witness else {
                    stats.bump(&format!("diag_over_{kind}_no_witness_found"));
                    continue;
                };
                let taken: Vec<String> = walk
                    .classes
                    .iter()
                    .zip(&witness)
                    .filter(|&(_, &n)| n > 0)
                    .map(|(class, &n)| {
                        format!("{}:{}", class.name, class_flags(class)).replace(' ', "_")
                            + &format!("x{n}")
                    })
                    .collect();
                let tried_nodes: Vec<&Node> =
                    walk.nodes.iter().filter(|n| n.used == witness).collect();
                let verdict = if tried_nodes.is_empty() {
                    "walk_never_tapped_the_witness"
                } else if tried_nodes.iter().any(|n| offered(n)) {
                    "walk_offers_it_elsewhere"
                } else {
                    "engine_refuses_at_the_witness"
                };
                stats.bump(&format!("diag_over_{kind}_{verdict}"));
                if verdict != "walk_offers_it_elsewhere" && stats.diag_examples.len() < 400 {
                    let depth_of = |n: &Node| n.edges.len();
                    let nodes_by_depth: Vec<usize> = (0..=DEPTH_CAP)
                        .map(|d| walk.nodes.iter().filter(|n| depth_of(n) == d).count())
                        .collect();
                    let singles: Vec<String> = walk
                        .classes
                        .iter()
                        .zip(&witness)
                        .enumerate()
                        .filter(|&(_, (_, &n))| n > 0)
                        .map(|(k, (class, _))| {
                            let nodes: Vec<&Node> = walk
                                .nodes
                                .iter()
                                .filter(|n| n.edges.len() == 1 && n.edges[0].class == k)
                                .collect();
                            format!(
                                "{} taps {:?} priced {:?} single_nodes {}",
                                class.name,
                                class.taps,
                                class.priced,
                                nodes.len()
                            )
                        })
                        .collect();
                    let what = if index < cards {
                        format!("card #{index}")
                    } else {
                        format!("ability {:?}", asked.abilities[index - cards])
                    };
                    stats.diag_examples.push(format!(
                        "{kind} {what} {verdict}: witness [{}]; board [{}]; nodes {}, by depth {:?}, nodes with exactly the witness {}; walk-used {:?}; singles [{}]",
                        taken.join(", "),
                        walk.classes.iter().map(|c| format!("{}x{}", c.members.len(), c.name)).collect::<Vec<_>>().join(", "),
                        walk.nodes.len(),
                        nodes_by_depth,
                        tried_nodes.len(),
                        node.used,
                        singles.join("; ")
                    ));
                }
                for part in &taken {
                    stats.bump(&format!("diag_over_{kind}_{verdict}_with_{part}"));
                }
            } else {
                // The walk pays: which permanents does its smallest witness tap?
                let witness = walk
                    .nodes
                    .iter()
                    .filter(|n| offered(n) && n.used.iter().zip(&left).all(|(u, l)| u <= l))
                    .min_by_key(|n| n.used.iter().map(|&u| u32::from(u)).sum::<u32>());
                let Some(witness) = witness else {
                    stats.bump(&format!("diag_under_{kind}_no_witness"));
                    continue;
                };
                stats.bump(&format!("diag_under_{kind}"));
                for (class, &n) in walk.classes.iter().zip(&witness.used) {
                    if n > 0 {
                        stats.bump(&format!(
                            "diag_under_{kind}_with_{}:{}",
                            class.name.replace(' ', "_"),
                            class_flags(class).replace(' ', "_")
                        ));
                    }
                }
            }
        }
    }
}

/// Reads the same candidates through `baylee_mana_net::options` and tallies
/// where its bits differ from the walk's (`agree`), for every reading of
/// [`variants`]. Returns the vectors of the reading with every field.
#[allow(
    clippy::too_many_arguments,
    reason = "One situation's read-only pieces"
)]
fn compare_static(
    view: &PlayerView,
    legal: &LegalActions,
    card: ObjectId,
    asked: &Asked,
    walk: &Exploration,
    payments: &[&Node],
    planner: &Node,
    vectors: &[Vec<i32>],
    planner_vector: &[i32],
    stats: &mut Stats,
) -> Vec<Vec<i32>> {
    let nodes: Vec<&Node> = payments
        .iter()
        .copied()
        .chain(std::iter::once(planner))
        .collect();
    let prices = tap_prices(walk);
    let life = walk.nodes[0].life;
    let build = |features: Features| -> StaticInput {
        let sources = baylee_ai::seat_mana_sources(view, legal);
        let restricted = baylee_ai::spend::restricted_sources(view, legal);
        let specs = demand_specs(view, legal, asked, walk);
        let spell = card_spec(view, legal, card);
        let facts = Facts {
            view,
            legal,
            sources: &sources,
            restricted: &restricted,
            walk: &walk.classes,
            prices: &prices,
            spell: Some(&spell),
            life,
        };
        #[cfg(test)]
        super::tests::fast_equals_reference(&facts, &specs, features, &walk.nodes);
        StaticInput::new(&facts, &specs, features)
    };
    let read = |features: Features| -> (Vec<Vec<i32>>, usize) {
        let input = build(features);
        let outcomes: Vec<Outcome> = nodes
            .iter()
            .map(|node| input.outcome(&node.used, node.priced))
            .collect();
        (
            nodes
                .iter()
                .zip(&outcomes)
                .map(|(node, out)| asked.static_vector(out, node))
                .collect(),
            input.unread,
        )
    };
    // The reading with every field, timed as the runtime would run it.
    let started = Instant::now();
    let (all, unread) = read(Features::ALL);
    let total_ns = started.elapsed();
    let ns = |time: std::time::Duration| u32::try_from(time.as_nanos()).unwrap_or(u32::MAX);
    stats.static_ns.push(ns(total_ns));
    stats.core_ns.push(ns(total_ns));
    if unread > 0 {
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
    let specs = demand_specs(view, legal, asked, walk);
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
                "card {} cost {:?} alternatives {:?}",
                view.hand
                    .iter()
                    .find(|hand| hand.id == id)
                    .map_or("?", |hand| hand.name.as_str()),
                specs[index].cost,
                specs[index].alternatives
            )
        } else if index < cards + asked.abilities.len() {
            let (id, at) = asked.abilities[index - cards];
            format!(
                "ability {at} of {} cost {:?}",
                view.object(id).map_or("?", |o| &*o.name),
                specs[index].cost
            )
        } else {
            PART_NAMES[asked.part(index)].to_owned()
        };
        let board: Vec<String> = walk
            .classes
            .iter()
            .map(|class| {
                format!(
                    "{}x {} {:?}",
                    class.members.len(),
                    class.name,
                    &class.features[6..24]
                )
            })
            .collect();
        let spell_spec = card_spec(view, legal, card);
        let prices_text: Vec<String> = walk
            .classes
            .iter()
            .zip(&prices)
            .filter(|(_, by_tap)| by_tap.values().any(|price| *price != (0, 0)))
            .map(|(class, by_tap)| format!("{} {:?}", class.name, by_tap))
            .collect();
        let pool = view
            .seat(view.decision_player.unwrap_or(view.seat))
            .map(|seat| seat.mana_pool);
        format!(
            "{what}: walk {w}, static {s}; spell {:?} alts {:?}{}; pool {:?}; prices [{}]; after taps [{}]; board [{}]",
            spell_spec.cost,
            spell_spec.alternatives,
            if spell_spec.only_alternatives {
                " (only)"
            } else {
                ""
            },
            pool.map(|p| [p.white, p.blue, p.black, p.red, p.green, p.colorless]),
            prices_text.join("; "),
            used.join(", "),
            board.join(", ")
        )
    };
    if std::env::var_os("MANA_ALL_ONLY").is_some() {
        // Large paired runs: the full input only, no ablation or diagnosis.
        agree::tally(
            stats,
            "var_all_",
            &PART_NAMES,
            &|index| asked.part(index),
            &walk_vectors,
            &all,
            None,
        );
        return all;
    }
    let mut by_name: Vec<(String, Vec<Vec<i32>>)> = Vec::new();
    for (name, features) in variants() {
        let vectors = if features == Features::ALL {
            all.clone()
        } else {
            read(features).0
        };
        by_name.push((name, vectors));
    }
    for (name, vectors) in &by_name {
        agree::tally(
            stats,
            &format!("var_{name}_"),
            &PART_NAMES,
            &|index| asked.part(index),
            &walk_vectors,
            vectors,
            (name == "all").then_some(&describe as &dyn Fn(usize, usize, i32, i32) -> String),
        );
    }
    let singles: Vec<Vec<Vec<i32>>> = by_name[1..=Features::NAMES.len()]
        .iter()
        .map(|(_, vectors)| vectors.clone())
        .collect();
    agree::attribute(
        stats,
        &Features::NAMES,
        &PART_NAMES,
        &|index| asked.part(index),
        &walk_vectors,
        &by_name[0].1,
        &singles,
        &all,
    );
    diagnose(
        stats,
        asked,
        walk,
        &nodes,
        &walk_vectors,
        &all,
        &build(Features::ALL),
    );
    all
}

/// The static pay bits of each of `nodes` with every class pouring what
/// `amounts` says (`baylee_ai::mana::amounts_after`): what the payment leaves
/// payable once the spell has resolved, by the static function.
#[allow(
    clippy::too_many_arguments,
    reason = "One situation's read-only pieces"
)]
pub(super) fn input_after(
    view: &PlayerView,
    legal: &LegalActions,
    card: ObjectId,
    asked: &Asked,
    walk: &Exploration,
    features: Features,
    amounts: &[u8],
    nodes: &[&Node],
) -> Vec<u16> {
    let sources = baylee_ai::seat_mana_sources(view, legal);
    let restricted = baylee_ai::spend::restricted_sources(view, legal);
    let specs = demand_specs(view, legal, asked, walk);
    let spell = card_spec(view, legal, card);
    let prices = tap_prices(walk);
    let facts = Facts {
        view,
        legal,
        sources: &sources,
        restricted: &restricted,
        walk: &walk.classes,
        prices: &prices,
        spell: Some(&spell),
        life: walk.nodes[0].life,
    };
    let input = StaticInput::new_after(&facts, &specs, features, Some(amounts));
    nodes
        .iter()
        .map(|node| {
            let out = input.outcome(&node.used, node.priced);
            fields(asked, &asked.static_vector(&out, node), None).pay
        })
        .collect()
}

/// A vector of [`Asked`] as the fields of a row candidate; `delta` is the life
/// and permanents change where the vector holds them as totals (the walk's).
fn fields(asked: &Asked, vector: &[i32], delta: Option<(i32, i32)>) -> mana4::Fields {
    let singles = asked.cards.len() + asked.abilities.len();
    let pairs = singles + asked.pairs.len();
    let pay = (0..singles)
        .filter(|&index| vector[index] > 0 && index + 1 < mana4::DEMANDS)
        .fold(0_u16, |mask, index| mask | 1 << (index + 1));
    let mut pair = 0_u32;
    for (at, &(a, b)) in asked.pairs.iter().enumerate() {
        let place = |id| asked.cards.iter().position(|&card| card == id);
        if vector[singles + at] > 0
            && let (Some(a), Some(b)) = (place(a), place(b))
            && a != b
            && a.max(b) < options::PAIR_DEMANDS
        {
            pair |= 1 << options::pair_index(a.min(b), a.max(b));
        }
    }
    let (life, permanents) = delta.unwrap_or((vector[pairs + 2], vector[pairs + 3]));
    mana4::Fields {
        pay,
        pair,
        creatures: vector[pairs],
        power: vector[pairs + 1],
        life,
        permanents,
    }
}

/// The smallest nodes of `walk` that cast `card`: no other casting node taps
/// a part of them.
pub(super) fn payments_of(walk: &Exploration, card: ObjectId) -> Vec<&Node> {
    let casting: Vec<&Node> = walk
        .nodes
        .iter()
        .filter(|node| node.castable.contains(&card))
        .collect();
    casting
        .iter()
        .copied()
        .filter(|node| {
            !casting.iter().any(|other| {
                other.used != node.used && other.used.iter().zip(&node.used).all(|(a, b)| a <= b)
            })
        })
        .collect()
}

/// The abilities a vector asks about: those some node of the walk offers
/// whose payability *differs* between the payments in `nodes` (the payments
/// and the planner's own), at most `cap` of them, in id order.
///
/// An ability no payment can touch (Sea Gate Loremaster's free `{T}` draw: its
/// permanent is no mana source, so no tap of a payment spends it) reads the
/// same after every payment. As a demand it tells a net nothing and, ranked
/// by object id, used to push out the abilities that do decide a payment once
/// the table held `cap` of them.
pub(super) fn abilities_asked(
    walk: &Exploration,
    nodes: &[&Node],
    cap: usize,
) -> Vec<(ObjectId, u32)> {
    walk.nodes
        .iter()
        .flat_map(|node| node.abilities.iter().copied())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter(|&ability| {
            let bit = |node: &Node| walk.pays_ability(ability, &walk.left(&node.used));
            nodes.first().is_some_and(|first| {
                let first = bit(first);
                nodes.iter().any(|node| bit(node) != first)
            })
        })
        .take(cap)
        .collect()
}

/// The C1-style judge on one v3 row, for the net given to the census
/// (`--net`, a `BMN2` net that reads the v2 prefix): the same worst-tie rule
/// as `check2`, once with the v2 labels and once with the v3 ones.
fn judge3(stats: &mut Stats, row: &[u8]) {
    use baylee_mana_net::shape2::{FLAG_DOMINATED, at};
    use baylee_mana_net::shape3;
    let Some(net) = NET.get() else {
        return;
    };
    let Some((first, scores)) = net.row_pick(shape3::v2_row(row)) else {
        return;
    };
    let Some(best) = scores[first] else {
        return;
    };
    let present: Vec<usize> = (0..scores.len())
        .filter(|&slot| scores[slot].is_some())
        .collect();
    let tied: Vec<usize> = present
        .iter()
        .copied()
        .filter(|&slot| scores[slot] == Some(best))
        .collect();
    let kind = if shape3::fell_back(row) {
        "fallback"
    } else {
        "resolved"
    };
    for (version, flag_of) in [
        (
            "v2",
            &(|slot: usize| shape3::slot(row, slot).0[at::LABEL_FLAGS] & FLAG_DOMINATED != 0)
                as &dyn Fn(usize) -> bool,
        ),
        ("v3", &|slot: usize| {
            shape3::dominated(shape3::slot(row, slot).1)
        }),
    ] {
        if !present.iter().any(|&slot| flag_of(slot)) {
            continue;
        }
        stats.bump(&format!("judge_{version}_open"));
        stats.bump(&format!("judge_{version}_open_{kind}"));
        if tied.iter().any(|&slot| flag_of(slot)) {
            stats.bump(&format!("judge_{version}_errors"));
            stats.bump(&format!("judge_{version}_errors_{kind}"));
        }
    }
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

/// The spell of a situation: what it is and where it is cast from.
pub(super) struct Spell {
    pub name: String,
    pub mana_value: u32,
    pub types: TypeSet,
    pub price: ManaCost,
    /// `baylee_mana_net::shape3::from`.
    pub source: u8,
}

fn source_name(source: u8) -> &'static str {
    use baylee_mana_net::shape3::from;
    match source {
        from::HAND => "hand",
        from::COMMAND => "command",
        from::GRAVEYARD => "graveyard",
        from::EXILE => "exile",
        _ => "other",
    }
}

/// Where the card `card`, which is not in the hand, is cast from.
fn zone_source(view: &PlayerView, card: ObjectId) -> u8 {
    use baylee_mana_net::shape3::from;
    let held = |zones: &Vec<Vec<baylee_view::PublicObject>>| {
        zones.iter().flatten().any(|object| object.id == card)
    };
    if held(&view.graveyards) {
        from::GRAVEYARD
    } else if held(&view.exile) {
        from::EXILE
    } else {
        from::OTHER
    }
}

/// The spell `card` the seat goes on to cast, priced as the client prices it
/// (`mana_run::spell_cost`): a hand card by its printed price and what the
/// table changes; with `Stats::outside`, a commander from the command zone by
/// its printed price and `{2}` more for each earlier cast, and any other
/// card the table offers a cast of by the cheapest way it lists. `None` (with
/// the reason counted) where there is no price to read or the price has an `{X}`.
pub(super) fn spell_of(
    view: &PlayerView,
    legal: &LegalActions,
    card: ObjectId,
    actor: PlayerId,
    stats: &mut Stats,
) -> Option<Spell> {
    use baylee_mana_net::shape3::from;
    if let Some(hand) = view.hand.iter().find(|hand| hand.id == card) {
        let Some((price, variable)) = price_of(view, legal, hand) else {
            stats.bump("skip_no_card_definition");
            return None;
        };
        if variable {
            stats.bump("skip_x_cost");
            return None;
        }
        return Some(Spell {
            name: hand.name.clone(),
            mana_value: hand.mana_value,
            types: hand.types,
            price,
            source: from::HAND,
        });
    }
    if !stats.outside {
        stats.bump("skip_not_cast_from_hand");
        return None;
    }
    let commander = view
        .seat(actor)
        .and_then(|seat| seat.commanders.iter().find(|c| c.object == card));
    let spell = if let Some(commander) = commander {
        let face = commander.card.and_then(|identity| {
            let def = baylee_cards::by_index(identity.index)?;
            let face = def
                .faces
                .get(usize::from(identity.face))
                .or(def.faces.first())?;
            Some((identity, face))
        });
        let Some((identity, face)) = face else {
            stats.bump("skip_outside_no_card_definition");
            return None;
        };
        if face.mana_cost.has_variable() {
            stats.bump("skip_outside_x_cost");
            return None;
        }
        Spell {
            name: commander.name.clone(),
            mana_value: face.mana_cost.cmc(),
            types: face.types,
            // The tax is `{2}` for each earlier cast from the command zone.
            price: baylee_ai::spell_price(
                view,
                card,
                Some(identity),
                legal,
                CastModeKind::Normal,
                face.mana_cost.with_more_generic(2 * commander.casts),
            ),
            source: from::COMMAND,
        }
    } else {
        let Some(object) = view.object(card) else {
            stats.bump("skip_outside_unknown_card");
            return None;
        };
        let cheapest = legal
            .cast_ways
            .iter()
            .filter(|(id, _)| *id == card)
            .map(|(_, way)| way.cost)
            .min_by_key(ManaCost::cmc);
        let Some(price) = cheapest else {
            stats.bump("skip_outside_no_price");
            return None;
        };
        if price.has_variable() {
            stats.bump("skip_outside_x_cost");
            return None;
        }
        Spell {
            name: object.name.to_string(),
            mana_value: object.mana_value,
            types: object.types,
            price,
            source: zone_source(view, card),
        }
    };
    stats.bump(&format!("outside_{}_seen", source_name(spell.source)));
    Some(spell)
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
    let Some(spell) = spell_of(view, legal, card, actor, stats) else {
        return false;
    };
    let price = spell.price;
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
        legacy_order: legacy_order(),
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
    for (what, count) in &walk.ignored {
        stats.sum_count(&format!("walk_ignored {what}"), *count);
    }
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
    let payments = payments_of(&walk, card);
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
            spell.name,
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
    let abilities = abilities_asked(
        &walk,
        &payments
            .iter()
            .copied()
            .chain([&planner])
            .collect::<Vec<_>>(),
        mana4::DEMANDS - 1 - cards.len(),
    );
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
        view,
        legal,
        card,
        &asked,
        &walk,
        &payments,
        &planner,
        &vectors,
        &planner_vector,
        stats,
    );

    // The v3 reading: the same payments continued through the resolution.
    let labels = stats.resolve.and_then(|answers| {
        let seed_ten = seed % 10 == 0;
        labels3::read(
            session,
            view,
            legal,
            card,
            answers,
            &walk,
            &asked,
            &payments,
            &planner,
            &vectors,
            &planner_vector,
            seed,
            stats.emit && seed_ten,
            stats,
        )
    });
    if let Some(labels) = &labels {
        let v2: Vec<Vec<i32>> = vectors
            .iter()
            .cloned()
            .chain([planner_vector.clone()])
            .collect();
        labels3::compare(stats, &v2, labels);
    }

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
    // What tells payments apart: the v3 vectors where the situation was
    // continued through the resolution, else the v2 ones.
    let label_vectors: &[Vec<i32>] = labels
        .as_ref()
        .map_or(&vectors[..], |labels| &labels.vectors[..payments.len()]);
    let distinct: BTreeSet<&Vec<i32>> = label_vectors.iter().collect();
    // The row: the spell's demand, the cards, the abilities; the payments in
    // the walk's order (no label chooses it), the planner's own flagged, or
    // added where no payment is it.
    let emit = |stats: &mut Stats| {
        let mut demands = vec![Demand {
            kind: 1,
            cost: Some(price),
            mana_value: spell.mana_value,
            types: spell.types,
            class: None,
            source_kind: 0,
            tap_only: false,
            targets: 0,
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
                source_kind: 0,
                tap_only: false,
                targets: 0,
            });
        }
        for &(id, index) in &asked.abilities {
            let cost = legal
                .unpaid_abilities
                .iter()
                .find(|(of, at, _)| (*of, *at) == (id, index))
                .map(|(.., cost)| *cost);
            let types = view
                .object(id)
                .map_or(TypeSet::EMPTY, |object| object.types);
            demands.push(Demand {
                kind: 3,
                tap_only: cost.is_some_and(|cost| cost.symbols().next().is_none()),
                cost,
                mana_value: 0,
                types: TypeSet::EMPTY,
                class: walk.class_of(id),
                source_kind: if types.contains(TypeSet::LAND) {
                    1
                } else if types.contains(TypeSet::CREATURE) {
                    2
                } else {
                    3
                },
                targets: 0,
            });
        }
        let root = &walk.nodes[0];
        let walk_delta = |node: &Node| {
            (
                node.life - root.life,
                i32::try_from(node.permanents).unwrap_or(0)
                    - i32::try_from(root.permanents).unwrap_or(0),
            )
        };
        let mut candidates: Vec<(mana4::Candidate, Option<mana4::After>)> = Vec::new();
        let planner_at = payments
            .iter()
            .enumerate()
            .find(|&(at, node)| {
                node.used == planner.used
                    && node.priced == planner.priced
                    && vectors[at] == planner_vector
            })
            .map(|(at, _)| at);
        let nodes = payments
            .iter()
            .copied()
            .zip(&vectors)
            .zip(&static_vectors)
            .map(|((node, vector), stat)| (node, vector, stat))
            .chain(planner_at.is_none().then(|| {
                (
                    &planner,
                    &planner_vector,
                    &static_vectors[static_vectors.len() - 1],
                )
            }));
        for (at, (node, vector, stat)) in nodes.enumerate() {
            let (life, permanents) = walk_delta(node);
            candidates.push((
                mana4::Candidate {
                    used: node.used.clone(),
                    priced: node.priced,
                    planner: planner_at == Some(at)
                        || (planner_at.is_none() && at == payments.len()),
                    statik: fields(&asked, stat, None),
                    walk: fields(&asked, vector, Some((life, permanents))),
                },
                labels.as_ref().map(|labels| labels.after[at]),
            ));
        }
        // Payments that tap the same permanents and leave the same, by both
        // answers, are one candidate; those that differ in either stay apart.
        let mut unique: Vec<(mana4::Candidate, Option<mana4::After>)> = Vec::new();
        for (candidate, after) in candidates {
            match unique.iter_mut().find(|(other, other_after)| {
                (
                    &other.used,
                    other.priced,
                    other.statik,
                    other.walk,
                    *other_after,
                ) == (
                    &candidate.used,
                    candidate.priced,
                    candidate.statik,
                    candidate.walk,
                    after,
                )
            }) {
                Some((same, _)) => {
                    same.planner |= candidate.planner;
                    stats.bump("v2_duplicates_merged");
                }
                None => unique.push((candidate, after)),
            }
        }
        let afters: Vec<Option<mana4::After>> = unique.iter().map(|(_, after)| *after).collect();
        let candidates: Vec<mana4::Candidate> =
            unique.into_iter().map(|(candidate, _)| candidate).collect();
        if candidates.len() > mana4::CANDIDATES {
            stats.bump("row_candidates_cut");
        }
        if demands.len() > mana4::DEMANDS {
            stats.bump("row_demands_cut");
        }
        let context = mana4::context(
            view,
            stats.format,
            walk.classes.len(),
            demands.len(),
            candidates.len(),
        );
        let row_started = Instant::now();
        let made = match &labels {
            Some(labels) => {
                let with: Vec<mana4::Candidate3> = candidates
                    .iter()
                    .zip(&afters)
                    .map(|(base, after)| mana4::Candidate3 {
                        base: base.clone(),
                        after: after.expect("a v3 candidate has its trailer"),
                    })
                    .collect();
                mana4::row3(
                    &walk.classes,
                    &labels.amounts,
                    &demands,
                    context,
                    spell.source,
                    &with,
                )
            }
            None if stats.resolve.is_some() => {
                stats.bump("v3_no_labels_no_row");
                return;
            }
            None => mana4::row(&walk.classes, &demands, context, &candidates),
        };
        let row_ns = row_started.elapsed();
        match made {
            Ok(Some(row)) => {
                // A v3 row is the v2 row and a trailer: everything v2 reads the prefix.
                let v3_row = row.clone();
                let row: Vec<u8> = if labels.is_some() {
                    baylee_mana_net::shape3::v2_row(&row).to_vec()
                } else {
                    row
                };
                if labels.is_some() {
                    judge3(stats, &v3_row);
                }
                runtime_probe(
                    view,
                    legal,
                    card,
                    &price,
                    stats.format,
                    &row,
                    &asked.abilities,
                    stats,
                );
                if let Some(net) = NET.get() {
                    let picked = Instant::now();
                    let pick = net.row_pick(&row);
                    let pick_ns = picked.elapsed();
                    std::hint::black_box(&pick);
                    let ns = |time: std::time::Duration| {
                        u32::try_from(time.as_nanos()).unwrap_or(u32::MAX)
                    };
                    let total = stats
                        .static_ns
                        .last()
                        .copied()
                        .unwrap_or(0)
                        .saturating_add(ns(row_ns))
                        .saturating_add(ns(pick_ns));
                    stats.total_ns.push(total);
                }
                // What the byte clamps and the cut changed against the full
                // vectors, and the rows whose answer no input can tell apart.
                let exact: Vec<_> = candidates
                    .iter()
                    .map(mana4::Candidate::walk_vector_exact)
                    .collect();
                let flags = baylee_mana_net::shape2::dominated(&exact);
                let kept = baylee_mana_net::shape2::candidates_of(&row);
                let cut = candidates.len() > mana4::CANDIDATES;
                if !cut
                    && kept.zip(&flags).any(|(bytes, &dominated)| {
                        (bytes[baylee_mana_net::shape2::at::LABEL_FLAGS]
                            == baylee_mana_net::shape2::FLAG_DOMINATED)
                            != dominated
                    })
                {
                    stats.bump("v2_clamp_changed_flags");
                }
                if mana4::input_twins_disagree(&row) {
                    stats.bump("v2_rows_input_twins_with_different_labels");
                }
                if flags.iter().any(|&dominated| dominated) {
                    stats.bump("v2_rows_open");
                }
                stats
                    .rows
                    .extend_from_slice(if labels.is_some() { &v3_row } else { &row });
                stats.row_seats.push(actor.get());
                stats.bump("rows");
                if spell.source != baylee_mana_net::shape3::from::HAND {
                    stats.bump(&format!("rows_from_{}", source_name(spell.source)));
                    if baylee_mana_net::shape3::fell_back(&v3_row) {
                        stats.bump(&format!("rows_from_{}_fallback", source_name(spell.source)));
                    }
                }
            }
            Ok(None) => stats.bump("row_classes_over_32"),
            // The row's labels do not read back from its own walk fields: a bug, not data.
            Err(why) => panic!("row self-check failed: {why}"),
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
    let row_in_game = (stats.rows.len() > rows_before).then_some(
        rows_before
            / if labels.is_some() {
                baylee_mana_net::shape3::ROW_BYTES
            } else {
                mana4::ROW_BYTES
            },
    );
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
                "spell": spell.name, "cost": format!("{price:?}"),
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
            spell.name,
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

    /// The G3 cases in `tests/mana_catalog`: one file per case, a table, a
    /// spell, the payments the labeler must find and the abilities each keeps.
    #[test]
    fn the_catalogue_cases_read_as_written() {
        use baylee_train::mana4::scenario::{ME, find, first_main, table};
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/mana_catalog");
        let mut files: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        files.sort();
        assert!(files.len() >= 7, "the cases are missing");
        let strings = |v: &serde_json::Value| -> Vec<String> {
            v.as_array()
                .unwrap()
                .iter()
                .map(|s| s.as_str().unwrap().to_owned())
                .collect()
        };
        for file in files {
            let case: serde_json::Value =
                serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
            let name = file.file_name().unwrap().to_string_lossy().into_owned();
            let (hand, board) = (strings(&case["hand"]), strings(&case["board"]));
            let (hand_refs, board_refs): (Vec<&str>, Vec<&str>) = (
                hand.iter().map(String::as_str).collect(),
                board.iter().map(String::as_str).collect(),
            );
            let library = case["library"]
                .as_u64()
                .map(|n| usize::try_from(n).unwrap());
            let mut session = table((&hand_refs, &board_refs), (&[], &[]), library);
            let (_, view) = first_main(&mut session);
            let walk = explore(
                &session,
                ME,
                1,
                Limits {
                    nodes: NODE_CAP,
                    depth: DEPTH_CAP,
                    legacy_order: false,
                },
                &|_| false,
            )
            .unwrap();
            let label =
                |(id, index): (ObjectId, u32)| format!("{}#{index}", view.object(id).unwrap().name);
            let card = find(&view, case["spell"].as_str().unwrap());
            let payments = payments_of(&walk, card);
            let nodes: Vec<&Node> = payments.clone();
            let asked = abilities_asked(&walk, &nodes, DEMAND_CAP);
            let mut got: BTreeSet<(Vec<String>, Vec<String>)> = BTreeSet::new();
            for node in &payments {
                let mut taps: Vec<String> = walk
                    .classes
                    .iter()
                    .zip(&node.used)
                    .flat_map(|(class, &used)| vec![class.name.clone(); usize::from(used)])
                    .collect();
                taps.sort();
                let left = walk.left(&node.used);
                let mut keeps: Vec<String> = node_abilities(&walk)
                    .into_iter()
                    .filter(|&ability| walk.pays_ability(ability, &left))
                    .map(label)
                    .collect();
                keeps.sort();
                got.insert((taps, keeps));
            }
            let want: BTreeSet<(Vec<String>, Vec<String>)> = case["payments"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| {
                    let (mut taps, mut keeps) = (strings(&p["taps"]), strings(&p["keeps"]));
                    taps.sort();
                    keeps.sort();
                    (taps, keeps)
                })
                .collect();
            assert_eq!(got, want, "{name}: payments and the abilities each keeps");
            let mut offered: Vec<String> =
                walk.nodes[0].abilities.iter().copied().map(label).collect();
            offered.sort();
            let mut want_offered = strings(&case["offered"]);
            want_offered.sort();
            assert_eq!(
                offered, want_offered,
                "{name}: abilities offered at the root"
            );
            let mut asked: Vec<String> = asked.into_iter().map(label).collect();
            asked.sort();
            let mut want_asked = strings(&case["asked"]);
            want_asked.sort();
            assert_eq!(asked, want_asked, "{name}: abilities a vector asks about");
        }
    }

    /// Every ability any node of the walk offers.
    fn node_abilities(walk: &Exploration) -> BTreeSet<(ObjectId, u32)> {
        walk.nodes
            .iter()
            .flat_map(|node| node.abilities.iter().copied())
            .collect()
    }

    /// With more free abilities than the cap, the ones that decide a payment
    /// are asked for, not the first by object id.
    #[test]
    fn constant_abilities_do_not_crowd_out_the_deciding_one() {
        use baylee_train::mana4::scenario::{ME, find, first_main, table};
        let mut session = table(
            (
                &["Savannah Lions"],
                &[
                    "Sea Gate Loremaster",
                    "Karakas",
                    "Plains",
                    "Isamaru, Hound of Konda",
                ],
            ),
            (&[], &[]),
            None,
        );
        let (_, view) = first_main(&mut session);
        let walk = explore(
            &session,
            ME,
            1,
            Limits {
                nodes: NODE_CAP,
                depth: DEPTH_CAP,
                legacy_order: false,
            },
            &|_| false,
        )
        .unwrap();
        let payments = payments_of(&walk, find(&view, "Savannah Lions"));
        let karakas = find(&view, "Karakas");
        assert_eq!(abilities_asked(&walk, &payments, 8), vec![(karakas, 1)]);
        assert_eq!(abilities_asked(&walk, &payments, 1), vec![(karakas, 1)]);
        assert!(node_abilities(&walk).len() >= 2);
    }
}

/// `MANA_RUNTIME_DIAG=1`: words one situation whose client row is not the
/// census's: which part differs, and the candidates only one side has.
fn diagnose_row(
    own: &[u8],
    row: &[u8],
    ours: &[&[u8]],
    theirs: &[&[u8]],
    demands: bool,
    context: bool,
) {
    use baylee_mana_net::shape2::{OFFSETS, at};
    let hex = |bytes: &[u8]| {
        bytes
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    };
    let mut text = String::from("RUNTIME_DIAG");
    if !demands {
        for (slot, (a, b)) in own[OFFSETS[1]..OFFSETS[2]]
            .chunks(24)
            .zip(row[OFFSETS[1]..OFFSETS[2]].chunks(24))
            .enumerate()
        {
            if a != b {
                text.push_str(&format!(
                    "\n  demand {slot}: client {} census {}",
                    hex(a),
                    hex(b)
                ));
            }
        }
    }
    if !context {
        text.push_str(&format!(
            "\n  context: client {} census {}",
            hex(&own[OFFSETS[2]..OFFSETS[3]]),
            hex(&row[OFFSETS[2]..OFFSETS[3]])
        ));
    }
    for (name, side, other) in [("client only", ours, theirs), ("census only", theirs, ours)] {
        for candidate in side.iter().filter(|candidate| !other.contains(candidate)) {
            let used = &candidate[..at::TAPS];
            let used = &used[..used
                .iter()
                .rposition(|&byte| byte != 0)
                .map_or(0, |last| last + 1)];
            text.push_str(&format!(
                "\n  {name}: used {used:?} taps {} priced {} rest {}",
                candidate[at::TAPS],
                candidate[at::PRICED],
                hex(&candidate[at::FLAGS..baylee_ai::mana::INPUT_BYTES])
            ));
        }
    }
    // One tag line a situation: which parts differ, for counting.
    let mut tags = Vec::new();
    if !demands {
        tags.push("demands".to_owned());
    }
    if !context {
        tags.push("context".to_owned());
    }
    let key = |candidate: &[u8]| candidate[..=at::PRICED].to_vec();
    let only = |side: &[&[u8]], other: &[&[u8]]| {
        side.iter()
            .filter(|c| !other.iter().any(|o| key(o) == key(c)))
            .count()
    };
    if only(ours, theirs) > 0 {
        tags.push(format!("client_only_taps{}", only(ours, theirs)));
    }
    if only(theirs, ours) > 0 {
        tags.push(format!("census_only_taps{}", only(theirs, ours)));
    }
    for (name, from, to) in [
        ("pay", at::FLAGS + 1, at::FLAGS + 3),
        ("pair", at::FLAGS + 3, at::FLAGS + 7),
        ("creatures", at::FLAGS + 7, at::FLAGS + 8),
        ("power", at::FLAGS + 8, at::FLAGS + 9),
        ("life", at::FLAGS + 9, at::FLAGS + 10),
        ("permanents", at::FLAGS + 10, at::FLAGS + 11),
    ] {
        let differs = ours.iter().any(|c| {
            theirs
                .iter()
                .any(|o| key(o) == key(c) && o[from..to] != c[from..to])
        });
        if differs {
            tags.push(name.to_owned());
        }
    }
    eprintln!("RTAG {}", tags.join(" "));
    eprintln!(
        "{text} (client {} census {} candidates)",
        ours.len(),
        theirs.len()
    );
}
