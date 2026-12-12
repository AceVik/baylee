//! Breadth-first walk over the mana taps a seat is offered.
//!
//! A fork is not cloneable, so every node is reached by forking the table
//! again and replaying the node's answers: about a third of a millisecond a
//! fork, which bounds a walk by its node count ([`Limits`]).
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt::Write as _;

use baylee_client_core::manaplan::Tap;
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_core::types::TypeSet;
use baylee_engine::choice::{LegalActions, Pending, PlayerAction};
use baylee_engine::engine::DeckKnowledge;
use baylee_gamehost::Session;
use baylee_view::PlayerView;

/// One way of tapping a permanent for mana.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum TapKind {
    /// A basic land type's own ability (`ActivateManaAbility`).
    Intrinsic,
    /// A printed mana ability, by index (`ActivateAbility`).
    Ability(u32),
}

impl TapKind {
    /// The way `tap` taps a permanent.
    #[must_use]
    pub const fn of(tap: Tap) -> Self {
        match tap {
            Tap::Intrinsic => Self::Intrinsic,
            Tap::Ability(index) => Self::Ability(index),
        }
    }

    /// The permanent and the way of a tap action; `None` for any other.
    #[must_use]
    pub const fn of_action(action: &PlayerAction) -> Option<(ObjectId, Self)> {
        match action {
            PlayerAction::ActivateManaAbility { source } => Some((*source, Self::Intrinsic)),
            PlayerAction::ActivateAbility {
                source,
                ability_index,
            } => Some((*source, Self::Ability(*ability_index))),
            _ => None,
        }
    }

    const fn action(self, source: ObjectId) -> PlayerAction {
        match self {
            Self::Intrinsic => PlayerAction::ActivateManaAbility { source },
            Self::Ability(ability_index) => PlayerAction::ActivateAbility {
                source,
                ability_index,
            },
        }
    }

    fn offered(self, legal: &LegalActions, source: ObjectId) -> bool {
        match self {
            Self::Intrinsic => legal.mana_abilities.contains(&source),
            Self::Ability(index) => legal.abilities.contains(&(source, index)),
        }
    }
}

/// Permanents no payment can tell apart: the same card, the same body, the
/// same ways of tapping it.
#[derive(Clone, Debug)]
pub struct Class {
    /// The card's name, for a reader.
    pub name: String,
    /// Its permanents, in id order.
    pub members: Vec<ObjectId>,
    /// The ways the planner's reading of the offer taps one.
    pub taps: Vec<TapKind>,
    /// Those of them the planner reads as costing something beyond the tap
    /// (a life, a counter, energy, a sacrifice, damage dealt by a trigger).
    pub priced: Vec<TapKind>,
    /// Those of them that spend mana first (a Signet, a filter land): they
    /// can only follow the taps that make the mana, whatever their class.
    pub converting: Vec<TapKind>,
    /// Its token (`encode::layout`, `class_columns`), the member count left
    /// for [`classes`] to fill in.
    pub features: [u8; super::encode::CLASS_FEATURES],
    /// Whether they are creatures.
    pub creature: bool,
    /// A creature's power, never negative.
    pub power: i32,
}

/// The classes of the permanents `legal` offers a mana tap on, by the
/// planner's reading of a source and every mana ability the engine offers.
#[must_use]
pub fn classes(view: &PlayerView, legal: &LegalActions) -> Vec<Class> {
    let sources = baylee_ai::seat_mana_sources(view, legal);
    let mut taps: BTreeMap<ObjectId, BTreeSet<TapKind>> = BTreeMap::new();
    let mut reading: BTreeMap<ObjectId, String> = BTreeMap::new();
    let mut priced: BTreeMap<ObjectId, BTreeSet<TapKind>> = BTreeMap::new();
    let mut converting: BTreeMap<ObjectId, BTreeSet<TapKind>> = BTreeMap::new();
    for source in &sources {
        let entry = taps.entry(source.id).or_default();
        entry.insert(TapKind::of(source.tap));
        if let Some(dear) = &source.dear {
            entry.insert(TapKind::of(dear.tap));
            priced
                .entry(source.id)
                .or_default()
                .insert(TapKind::of(dear.tap));
        }
        if source.priced {
            priced
                .entry(source.id)
                .or_default()
                .insert(TapKind::of(source.tap));
        }
        if let Some(converter) = &source.converter {
            entry.insert(TapKind::of(converter.tap));
            converting
                .entry(source.id)
                .or_default()
                .insert(TapKind::of(converter.tap));
        }
        let _ = write!(
            reading.entry(source.id).or_default(),
            "|{:?}{}{}{}{}{:?}{:?}{:?}",
            source.colors,
            source.amount,
            source.bundle,
            source.priced,
            source.snow,
            source.dear,
            source.converter,
            source.bonus
        );
    }
    for named in &legal.restricted_taps {
        for &(id, index) in &named.taps {
            taps.entry(id).or_default().insert(TapKind::Ability(index));
            let _ = write!(reading.entry(id).or_default(), "|r{:?}", named.spends);
        }
    }
    // Every mana ability the engine offers, not only the one a planner keeps
    // per permanent.
    for &(id, index) in &legal.abilities {
        if baylee_ai::is_mana_ability(view, id, index) {
            taps.entry(id).or_default().insert(TapKind::Ability(index));
        }
    }
    let restricted: BTreeSet<ObjectId> = legal
        .restricted_taps
        .iter()
        .flat_map(|named| named.taps.iter().map(|&(id, _)| id))
        .collect();
    let mut by_key: BTreeMap<String, Class> = BTreeMap::new();
    for (id, kinds) in taps {
        let object = view.object(id);
        let creature = object.is_some_and(|o| o.types.contains(TypeSet::CREATURE));
        let power = object
            .and_then(|o| o.power)
            .map_or(0, |power| i32::from(power).max(0));
        let key = format!(
            "{}|{:?}|{:?}|{:?}{}",
            object.map_or("", |o| &*o.name),
            object.and_then(|o| o.power),
            object.and_then(|o| o.toughness),
            kinds,
            reading.get(&id).map_or("", String::as_str),
        );
        by_key
            .entry(key)
            .or_insert_with(|| Class {
                name: object.map_or_else(String::new, |o| o.name.to_string()),
                members: Vec::new(),
                taps: kinds.into_iter().collect(),
                priced: priced.get(&id).into_iter().flatten().copied().collect(),
                converting: converting.get(&id).into_iter().flatten().copied().collect(),
                creature,
                power,
                features: features(view, legal, &sources, id, restricted.contains(&id)),
            })
            .members
            .push(id);
    }
    by_key
        .into_values()
        .map(|mut class| {
            class.features[0] = u8::try_from(class.members.len()).unwrap_or(u8::MAX);
            class
        })
        .collect()
}

/// One tap of a walk: a permanent of `class`, tapped `tap`'s way, with the
/// colours answered. Ordered, so that a multiset of taps is walked once.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Edge {
    /// Index into [`Exploration::classes`].
    pub class: usize,
    /// How it was tapped.
    pub tap: TapKind,
    /// The colours answered (`ManaColor as u8`), in the order asked.
    pub colors: Vec<u8>,
}

/// The table after one multiset of taps.
#[derive(Clone, Debug)]
pub struct Node {
    /// The taps, in order.
    pub edges: Vec<Edge>,
    /// The answers that reach it from the root.
    pub actions: Vec<PlayerAction>,
    /// Permanents tapped, per class.
    pub used: Vec<u16>,
    /// Taps among them the planner reads as priced ([`Class::priced`]).
    pub priced: u16,
    /// What the engine calls castable here.
    pub castable: BTreeSet<ObjectId>,
    /// The activated abilities offered here that are no tap of a class.
    pub abilities: BTreeSet<(ObjectId, u32)>,
    /// The seat's life.
    pub life: i32,
    /// The permanents the seat controls.
    pub permanents: usize,
}

/// Bounds of one walk.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// Nodes kept; past it the walk stops and says so.
    pub nodes: usize,
    /// Taps of one node.
    pub depth: usize,
    /// Walk the taps in class order alone, as P2 and P2b did: a converter
    /// whose class comes before the class that feeds it is never reached.
    pub legacy_order: bool,
}

/// A finished walk.
#[derive(Clone, Debug)]
pub struct Exploration {
    /// The classes its edges index.
    pub classes: Vec<Class>,
    /// Every node, the root (no tap) first, in order of depth.
    pub nodes: Vec<Node>,
    /// Whether [`Limits::nodes`] cut it short: a thing no node shows payable
    /// may then be payable all the same.
    pub cut: bool,
    /// Forks made.
    pub forks: usize,
    /// What the walk could not follow, by the kind of question or refusal
    /// that ended a tap (`ChooseX`, `refused`, `not_priority`), with counts.
    pub ignored: BTreeMap<String, usize>,
}

/// The fork of `session` for `player` after `actions`, when every one is taken.
fn replayed(
    session: &Session,
    player: PlayerId,
    seed: u64,
    actions: &[PlayerAction],
) -> Option<baylee_gamehost::SimulationSession> {
    let mut fork = session.fork_for(player, DeckKnowledge::Known, seed).ok()?;
    for action in actions {
        fork.act_slice(player, action.clone(), 0).ok()?;
    }
    Some(fork)
}

/// Reads a node off the fork that `actions` reached, when the seat is back at
/// priority there.
fn read(
    fork: &baylee_gamehost::SimulationSession,
    player: PlayerId,
    classes: &[Class],
    edges: Vec<Edge>,
    actions: Vec<PlayerAction>,
) -> Option<(Node, LegalActions)> {
    let (Pending::Priority { legal, .. }, view) = fork.view_for_with_context(player)? else {
        return None;
    };
    let actor = view.decision_player.unwrap_or(view.seat);
    let mut used = vec![0_u16; classes.len()];
    for edge in &edges {
        used[edge.class] += 1;
    }
    let is_tap = |id: ObjectId, index: u32| {
        classes.iter().any(|class| {
            class.members.contains(&id) && class.taps.contains(&TapKind::Ability(index))
        })
    };
    let priced = edges
        .iter()
        .filter(|edge| classes[edge.class].priced.contains(&edge.tap))
        .count();
    let node = Node {
        edges,
        actions,
        used,
        priced: u16::try_from(priced).unwrap_or(u16::MAX),
        castable: legal.castable.iter().copied().collect(),
        abilities: legal
            .abilities
            .iter()
            .copied()
            .filter(|&(id, index)| {
                !is_tap(id, index) && !baylee_ai::is_mana_ability(&view, id, index)
            })
            .collect(),
        life: view.seat(actor).map_or(0, |seat| seat.life),
        permanents: view
            .battlefield
            .iter()
            .filter(|object| object.controller == actor)
            .count(),
    };
    Some((node, *legal))
}

/// Walks the taps `player` is offered at `session`'s present priority.
/// `done` says a node needs no further tap (everything asked about is
/// castable there). `None` when the seat is not at priority.
pub fn explore(
    session: &Session,
    player: PlayerId,
    seed: u64,
    limits: Limits,
    done: &dyn Fn(&Node) -> bool,
) -> Option<Exploration> {
    let (Pending::Priority { legal, .. }, view) = session.view_for_with_context(player)? else {
        return None;
    };
    let classes = classes(&view, &legal);
    let mut forks = 1;
    let fork = replayed(session, player, seed, &[])?;
    let (root, root_legal) = read(&fork, player, &classes, Vec::new(), Vec::new())?;
    let mut nodes = vec![root];
    let mut queue: VecDeque<(usize, LegalActions)> = VecDeque::from([(0, root_legal)]);
    let mut cut = false;
    let mut ignored: BTreeMap<String, usize> = BTreeMap::new();
    // The order the taps of one multiset are tried in: taps that spend mana
    // come after the ones that make it.
    let rank = |class: usize, tap: TapKind| {
        (
            !limits.legacy_order && classes[class].converting.contains(&tap),
            class,
            tap,
        )
    };
    'walk: while let Some((at, legal)) = queue.pop_front() {
        if nodes[at].edges.len() >= limits.depth || done(&nodes[at]) {
            continue;
        }
        let last = nodes[at].edges.last().cloned();
        for (class_index, class) in classes.iter().enumerate() {
            for &tap in &class.taps {
                if last
                    .as_ref()
                    .is_some_and(|last| rank(class_index, tap) < rank(last.class, last.tap))
                {
                    continue;
                }
                let Some(&member) = class.members.iter().find(|&&id| tap.offered(&legal, id))
                else {
                    continue;
                };
                // The tap, then each colour it may be answered with.
                let mut open = vec![(vec![tap.action(member)], Vec::<u8>::new())];
                while let Some((tail, colors)) = open.pop() {
                    let mut actions = nodes[at].actions.clone();
                    actions.extend(tail.iter().cloned());
                    forks += 1;
                    let Some(fork) = replayed(session, player, seed, &actions) else {
                        *ignored.entry(format!("refused {:?}", tap)).or_default() += 1;
                        continue;
                    };
                    match fork.view_for_with_context(player) {
                        Some((Pending::ChooseColor { options, .. }, _)) if colors.len() < 4 => {
                            for color in options {
                                let mut tail = tail.clone();
                                tail.push(PlayerAction::ChooseColor(color));
                                let mut colors = colors.clone();
                                colors.push(color as u8);
                                open.push((tail, colors));
                            }
                        }
                        Some((Pending::Priority { .. }, _)) => {
                            let edge = Edge {
                                class: class_index,
                                tap,
                                colors,
                            };
                            if last.as_ref().is_some_and(|last| {
                                (rank(edge.class, edge.tap), &edge.colors)
                                    < (rank(last.class, last.tap), &last.colors)
                            }) {
                                continue;
                            }
                            let mut edges = nodes[at].edges.clone();
                            edges.push(edge);
                            if let Some((node, legal)) =
                                read(&fork, player, &classes, edges, actions)
                            {
                                if nodes.len() >= limits.nodes {
                                    cut = true;
                                    break 'walk;
                                }
                                nodes.push(node);
                                queue.push_back((nodes.len() - 1, legal));
                            }
                        }
                        Some((Pending::ChooseCards { options, min, max, .. }, _))
                            if tail.len() < 4 && !options.is_empty() =>
                        {
                            // A cost that takes other permanents (tap a
                            // creature, sacrifice, discard): the first ones
                            // the engine offers.
                            let count = usize::from(min.max(1)).min(usize::from(max)).min(options.len());
                            let mut tail = tail.clone();
                            tail.push(PlayerAction::ChooseObjects {
                                objects: options.iter().take(count).copied().collect(),
                            });
                            open.push((tail, colors));
                        }
                        Some((Pending::ChooseTargets { options, player_options, .. }, _))
                            if tail.len() < 4 && (!options.is_empty() || !player_options.is_empty()) =>
                        {
                            let mut tail = tail.clone();
                            tail.push(PlayerAction::ChooseTargets {
                                objects: options.iter().take(1).copied().collect(),
                                players: if options.is_empty() {
                                    player_options.iter().take(1).copied().collect()
                                } else {
                                    Vec::new()
                                },
                            });
                            open.push((tail, colors));
                        }
                        Some((Pending::ChooseNumber { min, max, .. }, _)) if tail.len() < 4 => {
                            let mut tail = tail.clone();
                            tail.push(PlayerAction::ChooseNumber(1.clamp(min, max)));
                            open.push((tail, colors));
                        }
                        Some((pending, _)) => {
                            let name = format!("{pending:?}");
                            let name = name.split([' ', '{', '(']).next().unwrap_or_default();
                            *ignored.entry(format!("pending {name} after {}", classes[class_index].name)).or_default() += 1;
                        }
                        None => {
                            let other = fork
                                .view_for_with_payment_context(player)
                                .map(|(p, _)| format!("{p:?}"))
                                .or_else(|| fork.view_for_with_announcement_context(player).map(|(p, _)| format!("{p:?}")));
                            let other = other.or_else(|| Some(format!("RAW {:?}", fork.pending())));
                            let other = other.map(|s| s.chars().take(300).collect::<String>());
                            *ignored.entry(format!("no_view after {} {:?} other {:?} actions {:?} colors {:?}", classes[class_index].name, tap, other, tail.iter().map(|a| format!("{a:?}").chars().take(70).collect::<String>()).collect::<Vec<_>>(), colors)).or_default() += 1;
                        }
                    }
                }
            }
        }
    }
    Some(Exploration {
        classes,
        nodes,
        cut,
        forks,
        ignored,
    })
}

impl Exploration {
    /// The class `id` belongs to.
    #[must_use]
    pub fn class_of(&self, id: ObjectId) -> Option<usize> {
        self.classes
            .iter()
            .position(|class| class.members.contains(&id))
    }

    /// What is left per class after `used`.
    #[must_use]
    pub fn left(&self, used: &[u16]) -> Vec<u16> {
        self.classes
            .iter()
            .zip(used)
            .map(|(class, &used)| {
                u16::try_from(class.members.len())
                    .unwrap_or(u16::MAX)
                    .saturating_sub(used)
            })
            .collect()
    }

    /// Whether some node pays for `card` with taps of `left` alone.
    #[must_use]
    pub fn pays_card(&self, card: ObjectId, left: &[u16]) -> bool {
        self.nodes
            .iter()
            .any(|node| node.castable.contains(&card) && within(&node.used, left))
    }

    /// Whether some two nodes pay for `a` and `b` out of `left` between them.
    #[must_use]
    pub fn pays_both(&self, a: ObjectId, b: ObjectId, left: &[u16]) -> bool {
        self.nodes
            .iter()
            .filter(|first| first.castable.contains(&a) && within(&first.used, left))
            .any(|first| {
                let rest: Vec<u16> = left
                    .iter()
                    .zip(&first.used)
                    .map(|(left, used)| left - used)
                    .collect();
                self.pays_card(b, &rest)
            })
    }

    /// Whether some node offers `ability` with taps of `left` alone and its
    /// own permanent, where that is one of a class, still untapped.
    #[must_use]
    pub fn pays_ability(&self, ability: (ObjectId, u32), left: &[u16]) -> bool {
        let own = self.class_of(ability.0);
        self.nodes.iter().any(|node| {
            node.abilities.contains(&ability)
                && within(&node.used, left)
                && own.is_none_or(|class| left[class] > node.used[class])
        })
    }
}

/// Whether `used` takes no more of any class than `left` holds.
fn within(used: &[u16], left: &[u16]) -> bool {
    used.iter().zip(left).all(|(used, left)| used <= left)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_multiset_fits_only_what_is_left_of_every_class() {
        assert!(within(&[1, 0, 2], &[1, 3, 2]));
        assert!(!within(&[2, 0, 0], &[1, 3, 2]));
    }

    #[test]
    fn edges_order_by_class_then_tap_then_colours() {
        let edge = |class, tap, colors: &[u8]| Edge {
            class,
            tap,
            colors: colors.to_vec(),
        };
        assert!(edge(0, TapKind::Ability(3), &[]) < edge(1, TapKind::Intrinsic, &[]));
        assert!(edge(1, TapKind::Intrinsic, &[]) < edge(1, TapKind::Ability(0), &[]));
        assert!(edge(1, TapKind::Ability(0), &[0]) < edge(1, TapKind::Ability(0), &[1]));
    }
}

/// The token of the class of `id` (`encode::layout`, `class_columns`), its
/// member count aside.
fn features(
    view: &PlayerView,
    legal: &LegalActions,
    sources: &[baylee_client_core::manaplan::Source],
    id: ObjectId,
    restricted: bool,
) -> [u8; super::encode::CLASS_FEATURES] {
    let byte = |value: usize| u8::try_from(value).unwrap_or(u8::MAX);
    let mut out = [0; super::encode::CLASS_FEATURES];
    if let Some(object) = view.object(id) {
        out[1] = u8::from(object.types.contains(TypeSet::CREATURE));
        out[2] = byte(usize::try_from(object.power.unwrap_or(0).max(0)).unwrap_or(0));
        out[3] = byte(usize::try_from(object.toughness.unwrap_or(0).max(0)).unwrap_or(0));
        out[4] = u8::from(object.types.contains(TypeSet::LAND));
        out[5] = u8::from(object.types.contains(TypeSet::ARTIFACT));
        out[23] = u8::from(object.summoning_sick);
    }
    let mut ways = 0;
    for source in sources.iter().filter(|source| source.id == id) {
        ways += 1 + usize::from(source.dear.is_some()) + usize::from(source.converter.is_some());
        let dear = source.dear.iter().flat_map(|dear| dear.colors.iter());
        let converted = source.converter.iter().flat_map(|c| c.colors.iter());
        for &color in source.colors.iter().chain(dear).chain(converted) {
            out[6 + color as usize] = 1;
        }
        out[12] = out[12].max(source.amount);
        out[13] |= u8::from(source.bundle);
        out[14] |= u8::from(source.snow);
        out[15] |= u8::from(source.priced);
        out[16] |= u8::from(source.dear.is_some());
        out[17] |= u8::from(source.converter.is_some());
        out[19] = out[19].max(byte(source.bonus.len()));
    }
    out[18] = u8::from(restricted);
    out[20] = byte(ways);
    out[21] = u8::from(
        legal
            .abilities
            .iter()
            .any(|&(of, index)| of == id && !baylee_ai::is_mana_ability(view, of, index)),
    );
    out[22] = u8::from(legal.unpaid_abilities.iter().any(|(of, ..)| *of == id));
    out
}

#[cfg(test)]
mod walk_tests {
    use super::*;
    use crate::mana4::scenario::{ME, find, first_main, table};

    const LIMITS: Limits = Limits {
        nodes: 400,
        depth: 4,
        legacy_order: false,
    };

    fn walked(hand: &[&str], board: &[&str], library: Option<usize>) -> (Exploration, PlayerView) {
        let mut session = table((hand, board), (&[], &[]), library);
        let (_, view) = first_main(&mut session);
        let walk = explore(&session, ME, 1, LIMITS, &|_| false).expect("a walk");
        (walk, view)
    }

    fn class<'a>(walk: &'a Exploration, name: &str) -> (usize, &'a Class) {
        walk.classes
            .iter()
            .enumerate()
            .find(|(_, class)| class.name == name)
            .unwrap_or_else(|| panic!("no class {name}: {:?}", walk.classes))
    }

    /// Whether some node that taps `name` once and nothing else casts `card`.
    fn alone_casts(walk: &Exploration, name: &str, card: ObjectId) -> bool {
        let at = class(walk, name).0;
        walk.nodes.iter().any(|node| {
            node.castable.contains(&card)
                && node.used[at] == 1
                && node.used.iter().sum::<u16>() == 1
        })
    }

    const ALLIES: [&str; 4] = [
        "Hada Freeblade",
        "Ondu Cleric",
        "Makindi Aeronaut",
        "Kabira Vindicator",
    ];

    /// Harabaz Druid pours X, the Allies its controller has: the walk finds
    /// the one tap that pays `{2}{G}` exactly when X is three or more.
    #[test]
    fn harabaz_druid_alone_pays_a_three_drop_from_three_allies_up() {
        for (allies, pays) in [(1, false), (3, true), (5, true)] {
            let mut board = vec!["Harabaz Druid"];
            board.extend(&ALLIES[..allies - 1]);
            let (walk, view) = walked(&["Centaur Courser"], &board, None);
            let card = find(&view, "Centaur Courser");
            assert_eq!(
                alone_casts(&walk, "Harabaz Druid", card),
                pays,
                "{allies} Allies"
            );
        }
    }

    /// A pain land has two mana abilities (colourless, or coloured for a
    /// life): both are taps of its class, the dearer one priced.
    #[test]
    fn both_mana_abilities_of_a_pain_land_are_taps_of_its_class() {
        let (walk, _) = walked(&["Grizzly Bears"], &["Llanowar Wastes"], None);
        let (_, wastes) = class(&walk, "Llanowar Wastes");
        assert_eq!(wastes.taps, vec![TapKind::Ability(0), TapKind::Ability(1)]);
        assert_eq!(wastes.priced.len(), 1);
        let used = |tap| {
            walk.nodes
                .iter()
                .any(|node| node.edges.iter().any(|edge| edge.tap == tap))
        };
        assert!(used(TapKind::Ability(0)) && used(TapKind::Ability(1)));
    }

    /// Both abilities of one source where the second needs a sacrifice: only
    /// offered while a creature can be given.
    #[test]
    fn a_second_mana_ability_that_needs_a_sacrifice_is_a_tap_only_with_one_to_give() {
        let (without, _) = walked(&[], &["Phyrexian Tower"], None);
        assert_eq!(
            class(&without, "Phyrexian Tower").1.taps,
            vec![TapKind::Ability(0)]
        );
        let (with, _) = walked(&[], &["Phyrexian Tower", "Grizzly Bears"], None);
        assert_eq!(
            class(&with, "Phyrexian Tower").1.taps,
            vec![TapKind::Ability(0), TapKind::Ability(1)]
        );
    }

    /// Harabaz Druid beside a Great Divide Guide has two taps on one
    /// permanent, `{T}: Add X` and the granted one mana: both are in its class
    /// and the walk uses both.
    #[test]
    fn a_granted_mana_ability_is_a_second_tap_beside_the_x_ability() {
        for allies in [1_usize, 3, 5] {
            let mut board = vec!["Harabaz Druid", "Great Divide Guide"];
            board.extend(&ALLIES[..allies - 1]);
            let (walk, view) = walked(&["Centaur Courser"], &board, None);
            let (_, druid) = class(&walk, "Harabaz Druid");
            assert_eq!(
                druid.taps,
                vec![TapKind::Ability(0), TapKind::Ability(1 << 31)],
                "{allies} Allies"
            );
            let seen = |tap| {
                walk.nodes.iter().any(|n| {
                    n.edges
                        .iter()
                        .any(|e| e.class == class(&walk, "Harabaz Druid").0 && e.tap == tap)
                })
            };
            assert!(seen(TapKind::Ability(0)) && seen(TapKind::Ability(1 << 31)));
            // X is three or more only with three Allies: the printed tap pays.
            let card = find(&view, "Centaur Courser");
            assert_eq!(alone_casts(&walk, "Harabaz Druid", card), allies >= 3);
        }
    }

    /// A free `{T}` ability of a permanent that is no mana source is on the
    /// ability list at every node, whatever the library holds.
    #[test]
    fn a_free_tap_ability_of_a_creature_is_offered_at_every_node() {
        for library in [Some(40), Some(1)] {
            let (walk, view) = walked(
                &["Centaur Courser"],
                &["Sea Gate Loremaster", "Forest", "Forest"],
                library,
            );
            let loremaster = find(&view, "Sea Gate Loremaster");
            assert!(walk.class_of(loremaster).is_none());
            assert!(
                walk.nodes
                    .iter()
                    .all(|node| node.abilities.contains(&(loremaster, 0))),
                "{library:?}"
            );
            assert!(walk.pays_ability((loremaster, 0), &walk.left(&walk.nodes[1].used)));
        }
    }

    /// A utility land's free `{T}` ability is listed while its land is
    /// untapped and a target exists, and drops out once the land is tapped
    /// for mana.
    #[test]
    fn a_utility_lands_ability_follows_its_target_and_its_tap() {
        let (without, _) = walked(&[], &["Karakas", "Plains"], None);
        assert!(without.nodes.iter().all(|node| node.abilities.is_empty()));
        let (with, view) = walked(&[], &["Karakas", "Plains", "Isamaru, Hound of Konda"], None);
        let karakas = find(&view, "Karakas");
        let at = class(&with, "Karakas").0;
        assert!(with.nodes[0].abilities.contains(&(karakas, 1)));
        for node in &with.nodes {
            assert_eq!(node.abilities.contains(&(karakas, 1)), node.used[at] == 0);
        }
    }
}
