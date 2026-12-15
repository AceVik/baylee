//! The continuation of a payment: the spell is cast with it, everybody passes
//! until the stack is empty, and what the seat has left is read in that fork.
//!
//! [`explore`](super::explore) reads a payment's afterstate *before* the
//! spell resolves, where a source that counts the battlefield (Harabaz Druid,
//! Gaea's Cradle) still pours what it poured. The spell grows it. This reads
//! the table after the resolution instead.
//!
//! A resolution may ask questions: a target, a choice of an enter trigger, a
//! "may". [`Answers::Strict`] answers none of them: the walk stops there, and
//! the situation falls back to the vector read before the resolution.
//! [`Answers::Default`] answers every candidate alike (the first target, the
//! smallest number, "no" to a "may", the first mode), which is a uniform
//! default and not a choice, so it never separates two payments by itself.
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_engine::engine::DeckKnowledge;
use baylee_gamehost::Session;
use baylee_view::{ObjectStatus, PlayerView};

use super::explore::Class;

/// Answers one resolution may take before it is given up.
const ANSWER_CAP: usize = 40;

/// How the questions a resolution asks are answered.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Answers {
    /// None: a question ends the resolution.
    Strict,
    /// The same default for every payment.
    Default,
}

/// The table after the spell resolved, for the seat.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Resolved {
    /// Mana left: what each untapped mana permanent of the classes would
    /// pour now. Mana floating in the pool is not counted: an overpaid tap
    /// (a Lotus Petal's three for one) empties at the end of the step, and
    /// counting it would make a spent source look like one kept.
    pub mana_left: i32,
    /// Untapped members of classes whose amount the planner did not read
    /// (counted as one mana each).
    pub unread: u32,
    /// Riders the cast gained: the spell can't be countered (read on the
    /// stack object, which the view does not show), and haste (read on the
    /// resolved permanent).
    pub riders: u8,
    /// Mana later: what every mana permanent of the classes that is still on
    /// the battlefield pours next turn: all of them but a tapped one that does
    /// not untap (Mana Vault). A source that was sacrificed to pay, or ran out
    /// of counters, is gone and counts nothing.
    pub future: i32,
}

/// Why a resolution gave no table.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Stopped {
    /// The table refused an answer: the kind of it.
    Refused(String),
    /// A question the answers do not cover (or none do): its kind.
    Asked(String),
    /// More answers than [`ANSWER_CAP`], or the spell never reached the stack.
    NoEnd,
}

impl Stopped {
    /// A short name for a tally.
    #[must_use]
    pub fn name(&self) -> String {
        match self {
            Self::Refused(what) => format!("refused {what}"),
            Self::Asked(what) => format!("asked {what}"),
            Self::NoEnd => "no end".to_owned(),
        }
    }
}

fn kind(pending: &Pending) -> String {
    let text = format!("{pending:?}");
    text.split([' ', '{', '('])
        .next()
        .unwrap_or_default()
        .to_owned()
}

/// The options of a question in the order they are taken. When every option
/// is a land the seat controls (a bounce land's or a Noggle Bridgebreaker's
/// "return a land you control to its owner's hand"), the lands the payment
/// already tapped go first, which is what a player who bounces a land does:
/// the first-listed land would otherwise cost the payment that left it
/// untapped a mana the other payments keep. Any other question keeps its order.
fn bounce_order(view: &PlayerView, player: PlayerId, options: &[ObjectId]) -> Vec<ObjectId> {
    let mut order = options.to_vec();
    let lands = options.iter().all(|&id| {
        on_battlefield(view, id).is_some_and(|object| {
            object.controller == player && object.types.contains(baylee_core::types::TypeSet::LAND)
        })
    });
    if lands {
        order.sort_by_key(|&id| {
            on_battlefield(view, id)
                .is_some_and(|object| !object.status.contains(ObjectStatus::TAPPED))
        });
    }
    order
}

/// The default answer to `pending`, where there is one.
fn default_answer(pending: &Pending, view: &PlayerView, player: PlayerId) -> Option<PlayerAction> {
    match pending {
        Pending::ChooseTargets {
            options,
            player_options,
            ..
        } if !options.is_empty() || !player_options.is_empty() => {
            Some(PlayerAction::ChooseTargets {
                objects: options.iter().take(1).copied().collect(),
                players: if options.is_empty() {
                    player_options.iter().take(1).copied().collect()
                } else {
                    Vec::new()
                },
            })
        }
        Pending::ChooseNumber { min, max, .. } => {
            Some(PlayerAction::ChooseNumber(1.clamp(*min, *max)))
        }
        Pending::YesNo { .. } => Some(PlayerAction::YesNo(false)),
        Pending::ChooseColor { options, .. } => {
            options.first().map(|&c| PlayerAction::ChooseColor(c))
        }
        Pending::ChooseCastMode { .. } => Some(PlayerAction::ChooseMode(0)),
        Pending::ChooseCards {
            options, min, max, ..
        } if !options.is_empty() => {
            let count = usize::from(*min).min(usize::from(*max)).min(options.len());
            Some(PlayerAction::ChooseObjects {
                objects: bounce_order(view, player, options)
                    .into_iter()
                    .take(count)
                    .collect(),
            })
        }
        _ => None,
    }
}

/// Plays `actions` (the taps of a payment), casts `card`, and lets everybody
/// pass until the spell has resolved; then reads the table for `player`.
///
/// # Errors
/// [`Stopped`], where the table refuses an answer or asks a question
/// `answers` does not cover.
pub fn resolve(
    session: &Session,
    player: PlayerId,
    seed: u64,
    actions: &[PlayerAction],
    card: ObjectId,
    classes: &[Class],
    answers: Answers,
) -> Result<Resolved, Stopped> {
    let mut fork = session
        .fork_for(player, DeckKnowledge::Known, seed)
        .map_err(|_| Stopped::Refused("fork".to_owned()))?;
    for action in actions
        .iter()
        .cloned()
        .chain([PlayerAction::CastSpell { card }])
    {
        fork.act_slice(player, action, 0)
            .map_err(|_| Stopped::Refused("tap or cast".to_owned()))?;
    }
    let mut on_stack = false;
    let mut uncounterable = false;
    for _ in 0..ANSWER_CAP {
        let pending = fork.pending().clone();
        let Some(asked) = pending.asked() else {
            return Err(Stopped::Asked(kind(&pending)));
        };
        let action = if let Pending::Priority { .. } = pending {
            let view = fork.observe_view(player);
            if !view.stack.is_empty() {
                if !on_stack {
                    uncounterable = fork.state().object(card).is_some_and(|spell| {
                        spell
                            .riders
                            .contains(&baylee_engine::object::Rider::Uncounterable)
                    });
                }
                on_stack = true;
            } else if on_stack {
                return Ok(read(&view, classes, card, uncounterable));
            } else {
                // The spell is on no stack: it was not cast.
                return Err(Stopped::NoEnd);
            }
            PlayerAction::PassPriority
        } else if answers == Answers::Default
            && let Some(action) = default_answer(&pending, &fork.observe_view(player), player)
        {
            action
        } else {
            return Err(Stopped::Asked(kind(&pending)));
        };
        fork.act_slice(asked, action, 0)
            .map_err(|_| Stopped::Refused(kind(&pending)))?;
    }
    Err(Stopped::NoEnd)
}

/// The permanent `id` on the battlefield (the view's `object` also finds
/// cards in a graveyard: a Lotus Petal that was sacrificed is still there).
fn on_battlefield(view: &PlayerView, id: ObjectId) -> Option<&baylee_view::PublicObject> {
    view.battlefield.iter().find(|object| object.id == id)
}

/// What `view` shows `player` has left.
fn read(view: &PlayerView, classes: &[Class], card: ObjectId, uncounterable: bool) -> Resolved {
    let haste = view
        .object(card)
        .is_some_and(|object| object.keywords & baylee_cards_dsl::KeywordSet::HASTE.bits() != 0);
    let mut mana_left = 0_i32;
    let mut unread = 0_u32;
    let mut future = 0_i32;
    for class in classes {
        // Per member: the counters it holds decide whether, and how much, it
        // pours next turn (depletion and mining counters, stored mana).
        for &id in &class.members {
            if let Some(object) = on_battlefield(view, id)
                && !(object.status.contains(ObjectStatus::TAPPED) && object.does_not_untap)
            {
                future += i32::from(baylee_ai::mana::pours_next(view, class, id));
            }
        }
        let untapped: Vec<ObjectId> = class
            .members
            .iter()
            .copied()
            .filter(|&id| {
                on_battlefield(view, id)
                    .is_some_and(|object| !object.status.contains(ObjectStatus::TAPPED))
            })
            .collect();
        let Some(&first) = untapped.first() else {
            continue;
        };
        let each = i32::from(baylee_ai::mana::pours(view, class, first));
        if class.features[12] == 0 {
            unread += u32::try_from(untapped.len()).unwrap_or(u32::MAX);
        }
        mana_left += each * i32::try_from(untapped.len()).unwrap_or(i32::MAX);
    }
    Resolved {
        mana_left,
        unread,
        riders: u8::from(uncounterable) + u8::from(haste),
        future,
    }
}

#[cfg(test)]
mod tests {
    use super::super::explore::{Limits, explore};
    use super::super::scenario::{ME, find, first_main, table};
    use super::*;

    const LIMITS: Limits = Limits {
        nodes: 400,
        depth: 4,
        legacy_order: false,
    };

    /// Every smallest casting payment of `spell` as the taps it makes (in
    /// words) and what its resolution leaves, answered by default.
    fn defaults(hand: &[&str], board: &[&str], spell: &str) -> Vec<(String, Resolved)> {
        let mut session = table((hand, board), (&[], &[]), None);
        let (_, view) = first_main(&mut session);
        let card = find(&view, spell);
        let walk = explore(&session, ME, 1, LIMITS, &|_| false).expect("a walk");
        let casting: Vec<_> = walk
            .nodes
            .iter()
            .filter(|node| node.castable.contains(&card))
            .collect();
        casting
            .iter()
            .filter(|node| {
                !casting.iter().any(|other| {
                    other.used != node.used
                        && other.used.iter().zip(&node.used).all(|(a, b)| a <= b)
                })
            })
            .map(|node| {
                let taps: Vec<String> = walk
                    .classes
                    .iter()
                    .zip(&node.used)
                    .filter(|&(_, &used)| used > 0)
                    .map(|(class, used)| format!("{used}x{}", class.name))
                    .collect();
                let resolved = resolve(
                    &session,
                    ME,
                    1,
                    &node.actions,
                    card,
                    &walk.classes,
                    Answers::Default,
                )
                .unwrap_or_else(|why| panic!("{taps:?}: {why:?}"));
                (format!("{taps:?}"), resolved)
            })
            .collect()
    }

    /// "Return a land you control to its owner's hand" (Noggle Bridgebreaker,
    /// the bounce lands' effect) takes a land the payment tapped: every
    /// payment leaves one untapped land and four on the table.
    #[test]
    fn a_bounced_land_is_one_the_payment_tapped() {
        let all = defaults(
            &["Noggle Bridgebreaker"],
            &["Forest", "Mountain", "Mountain", "Island", "Island"],
            "Noggle Bridgebreaker",
        );
        assert!(all.len() > 1, "{all:?}");
        for (taps, resolved) in &all {
            assert_eq!(
                (resolved.mana_left, resolved.future),
                (1, 4),
                "{taps}: {resolved:?}"
            );
        }
    }

    /// A mine with counters left is there next turn, one on its last counter
    /// is sacrificed by the payment; Hickory Woodlot (two mana a tap) too.
    #[test]
    fn counters_decide_what_a_source_pours_next_turn() {
        let later = |board: &[&str], source: &str| {
            let all = defaults(&["Llanowar Elves"], board, "Llanowar Elves");
            let (_, resolved) = all
                .iter()
                .find(|(taps, _)| taps.contains(source))
                .unwrap_or_else(|| panic!("no payment from {source}: {all:?}"));
            resolved.future
        };
        // Gemstone Mine enters with three counters, Hickory Woodlot with two.
        assert_eq!(later(&["Gemstone Mine", "Forest"], "Gemstone Mine"), 2);
        assert_eq!(later(&["Hickory Woodlot", "Forest"], "Hickory Woodlot"), 3);
    }

    /// Every smallest casting payment of `spell`, resolved both ways, in words.
    fn payments(hand: &[&str], board: &[&str], spell: &str) -> Vec<String> {
        let mut session = table((hand, board), (&[], &[]), None);
        let (_, view) = first_main(&mut session);
        let card = find(&view, spell);
        let walk = explore(&session, ME, 1, LIMITS, &|_| false).expect("a walk");
        let casting: Vec<_> = walk
            .nodes
            .iter()
            .filter(|node| node.castable.contains(&card))
            .collect();
        casting
            .iter()
            .filter(|node| {
                !casting.iter().any(|other| {
                    other.used != node.used
                        && other.used.iter().zip(&node.used).all(|(a, b)| a <= b)
                })
            })
            .map(|node| {
                let taps: Vec<String> = walk
                    .classes
                    .iter()
                    .zip(&node.used)
                    .filter(|&(_, &used)| used > 0)
                    .map(|(class, used)| format!("{used}x{}", class.name))
                    .collect();
                format!(
                    "{taps:?}: strict {:?}, default {:?}",
                    resolve(
                        &session,
                        ME,
                        1,
                        &node.actions,
                        card,
                        &walk.classes,
                        Answers::Strict
                    ),
                    resolve(
                        &session,
                        ME,
                        1,
                        &node.actions,
                        card,
                        &walk.classes,
                        Answers::Default
                    ),
                )
            })
            .collect()
    }

    #[test]
    #[ignore = "a spike: prints what a resolution asks"]
    fn spike_scenes() {
        for (hand, board, spell) in [
            (
                &["Ondu Cleric"][..],
                &["Harabaz Druid", "Hada Freeblade", "Plains", "Plains"][..],
                "Ondu Cleric",
            ),
            (
                &["Grizzly Bears"],
                &["Gaea's Cradle", "Grizzly Bears", "Forest", "Forest"],
                "Grizzly Bears",
            ),
            (
                &["Llanowar Elves"],
                &["Elvish Archdruid", "Forest", "Forest"],
                "Llanowar Elves",
            ),
        ] {
            println!("== {spell} with {board:?}");
            for line in payments(hand, board, spell) {
                println!("   {line}");
            }
        }
    }
}
