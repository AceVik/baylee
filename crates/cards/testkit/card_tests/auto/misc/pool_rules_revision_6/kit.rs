//! What the walks share: a driver that answers whatever a card asks.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::subtypes;
use baylee_engine::choice::CastModeKind;
use std::panic::{AssertUnwindSafe, catch_unwind};

/// The rules before the change and the first rules with it.
pub const BEFORE: u16 = 5;
pub const AFTER: u16 = 6;

/// Plays every case and names each card that fails in its own.
pub fn walk<T>(cases: &[T], card: impl Fn(&T) -> CardIndex, play: impl Fn(&T)) {
    let mut failed = Vec::new();
    for case in cases {
        if catch_unwind(AssertUnwindSafe(|| play(case))).is_err() {
            failed.push(baylee_cards::by_index(card(case)).unwrap().faces[0].name);
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}

/// How a walk answers.
#[derive(Clone, Copy)]
pub struct Answers<'a> {
    /// Taken wherever a target or card question offers them.
    pub pick: &'a [ObjectId],
    /// The answer to "you may". Every other yes/no question (a payment) is
    /// answered with yes.
    pub may: bool,
    /// The mode of a modal spell or ability; without one the first offered.
    pub mode: Option<CastModeKind>,
}

impl<'a> Answers<'a> {
    pub const fn yes(pick: &'a [ObjectId]) -> Self {
        Self {
            pick,
            may: true,
            mode: None,
        }
    }
}

/// What was asked on the way.
#[derive(Default)]
pub struct Asked {
    /// The players asked a "you may", in order.
    pub may: Vec<PlayerId>,
    /// Every object a target or card question offered.
    pub offered: Vec<ObjectId>,
}

/// Lets the stack empty. A question takes what `answers` picks, then as many
/// of the first offered as it needs; a search takes all it may.
#[track_caller]
pub fn play_out(e: &mut Engine<RegistryLookup>, answers: Answers<'_>) -> Asked {
    let mut asked = Asked::default();
    let choose = |options: &[ObjectId], min: usize, max: usize| -> Vec<ObjectId> {
        let mut chosen: Vec<ObjectId> = answers.pick.to_vec();
        chosen.retain(|id| options.contains(id));
        chosen.truncate(max);
        for id in options {
            if chosen.len() < min && !chosen.contains(id) {
                chosen.push(*id);
            }
        }
        chosen
    };
    for _ in 0..80 {
        let (player, action) = match e.pending().clone() {
            Pending::Priority { .. } if stack_is_empty(e) => return asked,
            Pending::Priority { player, .. } => (player, PlayerAction::PassPriority),
            Pending::YesNo { player, prompt, .. } => {
                let may = prompt == YesNoPrompt::MayDo;
                if may {
                    asked.may.push(player);
                }
                (player, PlayerAction::YesNo(answers.may || !may))
            }
            Pending::ChooseTargets {
                player,
                options,
                player_options,
                min,
                max,
                ..
            } => {
                asked.offered.extend(&options);
                let (min, max) = (usize::try_from(min).unwrap(), usize::try_from(max).unwrap());
                let objects = choose(&options, min, max);
                let players = player_options
                    .into_iter()
                    .take(min.saturating_sub(objects.len()))
                    .collect();
                (player, PlayerAction::ChooseTargets { objects, players })
            }
            Pending::ChooseCards {
                player,
                options,
                min,
                max,
                prompt,
                ..
            } => {
                asked.offered.extend(&options);
                let max = usize::from(max);
                let min = match prompt {
                    ChoicePrompt::SearchLibrary => max,
                    _ => usize::from(min),
                };
                let objects = choose(&options, min, max);
                (player, PlayerAction::ChooseObjects { objects })
            }
            Pending::ChooseCastMode {
                player, options, ..
            } => {
                let option = answers
                    .mode
                    .and_then(|mode| options.iter().find(|o| o.kind == mode))
                    .unwrap_or(&options[0]);
                let index = usize::try_from(option.index).unwrap();
                (player, PlayerAction::ChooseMode(index))
            }
            Pending::ChooseNumber { player, max, .. } => {
                (player, PlayerAction::ChooseNumber(max.min(2)))
            }
            Pending::ChooseSubtype { player, .. } => (
                player,
                PlayerAction::ChooseSubtype(subtypes::creature::BEAR),
            ),
            Pending::Arrange {
                player,
                cards,
                piles,
                ..
            } => {
                // All on the first pile: a scry keeps them on top.
                let mut answer = vec![vec![]; piles.len()];
                answer[0] = cards;
                (player, PlayerAction::Arrange { piles: answer })
            }
            other => panic!("the walk does not know {other:?}"),
        };
        e.apply(player, action).expect("the answer was offered");
    }
    panic!("still asking: {:?}", e.pending());
}

/// Floats enough mana of every kind for any card of the walks.
#[track_caller]
pub fn plenty(e: &mut Engine<RegistryLookup>) {
    lk::float(e, lk::P0, &ManaColor::ALL.map(|color| (color, 10)));
}

/// Casts `card` from player 0's hand and plays it out.
#[track_caller]
pub fn cast(e: &mut Engine<RegistryLookup>, card: CardIndex, answers: Answers<'_>) -> Asked {
    plenty(e);
    cast_with_floating(e, lk::P0, card);
    play_out(e, answers)
}

/// Activates ability `index` of player 0's `card` and plays it out.
#[track_caller]
pub fn use_it(
    e: &mut Engine<RegistryLookup>,
    card: CardIndex,
    index: u32,
    answers: Answers<'_>,
) -> Asked {
    plenty(e);
    activate(e, lk::P0, card, index);
    play_out(e, answers)
}
