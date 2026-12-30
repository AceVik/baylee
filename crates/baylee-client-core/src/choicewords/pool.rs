//! Every question of this kind the pool asks as something resolves, put
//! together as a seat gets it. The chooser of the client and the menu of the
//! language-model seat are held to the same list, so no card needs a row
//! written by hand for either.

use baylee_cards_dsl::{AbilityDef, ChooseMove, Effect};
use baylee_core::ids::{AbilityRef, Defender, ObjectId, PlayerId};
use baylee_core::mana::ManaCost;
use baylee_engine::choice::{CastModeDesc, CastModeKind, ChoicePrompt, Pending};
use baylee_engine::engine::DecisionNote;
use baylee_view::{AttackerView, CardIdentity, PlayerView, PublicObject, RulesFace, StackItem};

use super::asked::{self, Options};
use crate::interaction::Reselect;
use crate::test_support::{ViewBuilder, printed, token};

/// One question as the seat of its controller gets it.
#[derive(Clone, Debug)]
pub struct PoolQuestion {
    /// The card whose ability or spell is resolving.
    pub name: &'static str,
    /// The table while it resolves: its source, and it on top of the stack.
    pub view: PlayerView,
    /// The question, asked as modes are.
    pub pending: Pending,
    /// What the engine says beside it.
    pub note: DecisionNote,
}

/// Every numbering the engine may offer `choice` under, the whole one first.
pub(super) fn offers(choice: Options) -> Vec<Vec<usize>> {
    let first = |n: usize| (0..n).collect::<Vec<_>>();
    match choice {
        Options::Effects(options, _) => {
            let kept = options
                .iter()
                .filter(|effect| !matches!(effect, Effect::UntapSelf))
                .count();
            let mut offers = vec![first(options.len())];
            if kept != options.len() {
                offers.push(first(kept));
            }
            offers
        }
        Options::Kept(options, _) => vec![first(options.len()), vec![options.len() - 1]],
        Options::Shapes(shapes) => vec![first(shapes.len())],
        Options::Labels(labels) => vec![first(labels.len())],
        Options::Sides(choice) => vec![first(choice.labels.len())],
        // Any one of two costs may be out of reach.
        Options::Costs(costs, _) => vec![first(costs.len() + 1), first(costs.len())],
        Options::Numbers { min, max } => vec![(usize::from(min)..=usize::from(max)).collect()],
    }
}

/// The questions of every spell and every activated, triggered or loyalty
/// ability of the pool. What a card grants something else is asked by the
/// bearer's ability and is left to the walk over the definitions.
#[must_use]
pub fn pool_questions() -> Vec<PoolQuestion> {
    let mut questions = Vec::new();
    for def in baylee_cards::all() {
        for (face, name) in (0..).zip(def.faces.iter().map(|face| face.name)) {
            for (index, ability) in (0..).zip(def.abilities_for_face(usize::from(face))) {
                if matches!(ability, AbilityDef::Static(_)) {
                    continue;
                }
                for choice in asked::as_it_resolves(ability) {
                    let whole = offers(choice).swap_remove(0);
                    let spell = matches!(ability, AbilityDef::Spell { .. });
                    questions.push(question(
                        name,
                        RulesFace {
                            card: def.index,
                            face,
                        },
                        (!spell).then_some(index),
                        &whole,
                    ));
                }
            }
        }
    }
    questions
}

/// Both questions about two piles (CR 700.3) of every card of the pool that
/// has them made, as the player who makes them and then chooses would get
/// them: which cards are the first pile, and which pile.
#[must_use]
pub fn pile_questions() -> Vec<[PoolQuestion; 2]> {
    let mut questions = Vec::new();
    for def in baylee_cards::all() {
        for (face, name) in (0..).zip(def.faces.iter().map(|face| face.name)) {
            for (index, ability) in (0..).zip(def.abilities_for_face(usize::from(face))) {
                let face_down = asked::each_instruction(ability)
                    .into_iter()
                    .find_map(|effect| match effect {
                        Effect::RevealAndSeparate { .. } | Effect::SeparateIntoTwoPiles { .. } => {
                            Some(false)
                        }
                        Effect::SeparateFaceDownAndFaceUp { .. } => Some(true),
                        _ => None,
                    });
                if let Some(face_down) = face_down {
                    let printed_on = RulesFace {
                        card: def.index,
                        face,
                    };
                    let spell = matches!(ability, AbilityDef::Spell { .. });
                    questions.push(piles(
                        name,
                        printed_on,
                        (!spell).then_some(index),
                        face_down,
                    ));
                }
            }
        }
    }
    questions
}

/// The choice of cards for a hand of every ability of the pool that lets its
/// controller choose among cards by [`Effect::ChooseCardEx`], over one card of
/// theirs. Beside each, whether every such choice of the ability sends the
/// cards not chosen to the graveyard.
#[must_use]
pub fn hand_questions() -> Vec<(PoolQuestion, bool)> {
    let mut questions = Vec::new();
    for def in baylee_cards::all() {
        for (face, name) in (0..).zip(def.faces.iter().map(|face| face.name)) {
            for (index, ability) in (0..).zip(def.abilities_for_face(usize::from(face))) {
                let rest: Vec<ChooseMove> = asked::each_instruction(ability)
                    .into_iter()
                    .filter_map(|effect| match effect {
                        Effect::ChooseCardEx {
                            movement: ChooseMove::Hand,
                            not_chosen_movement,
                            ..
                        } => Some(*not_chosen_movement),
                        _ => None,
                    })
                    .collect();
                if rest.is_empty() {
                    continue;
                }
                let printed_on = RulesFace {
                    card: def.index,
                    face,
                };
                let spell = matches!(ability, AbilityDef::Spell { .. });
                let ability = (!spell).then_some(index);
                let offered = token(3, 0, "Bear", 2, 2);
                let pending = Pending::ChooseCards {
                    player: PlayerId::new(0),
                    options: vec![offered.id],
                    min: 0,
                    max: 1,
                    prompt: ChoicePrompt::PutIntoHand,
                    total: None,
                };
                let (view, object) = resolves(name, printed_on, ability, vec![offered]);
                let asked = PoolQuestion {
                    name,
                    view,
                    pending,
                    note: note(object, printed_on, ability),
                };
                let buried = rest.iter().all(|to| *to == ChooseMove::Graveyard);
                questions.push((asked, buried));
            }
        }
    }
    questions
}

fn piles(
    name: &'static str,
    printed_on: RulesFace,
    ability: Option<u32>,
    face_down: bool,
) -> [PoolQuestion; 2] {
    let (first, second) = (token(3, 0, "Bear", 2, 2), token(4, 0, "Cat", 1, 1));
    let player = PlayerId::new(0);
    let hidden = ObjectId::face_down_in_pile(0);
    [
        Pending::ChooseCards {
            player,
            options: vec![first.id, second.id],
            min: 0,
            max: 2,
            prompt: ChoicePrompt::FirstPile,
            total: None,
        },
        Pending::ChoosePile {
            player,
            piles: vec![
                vec![if face_down { hidden } else { first.id }],
                vec![second.id],
            ],
            label: None,
        },
    ]
    .map(|pending| {
        let (view, object) = resolves(
            name,
            printed_on,
            ability,
            vec![first.clone(), second.clone()],
        );
        PoolQuestion {
            name,
            view,
            pending,
            note: note(object, printed_on, ability),
        }
    })
}

/// Every ability and spell of the pool that has its controller sacrifice a
/// permanent of their choice, as it asks for one.
#[must_use]
pub fn sacrifice_questions() -> Vec<PoolQuestion> {
    let mut questions = Vec::new();
    for def in baylee_cards::all() {
        for (face, name) in (0..).zip(def.faces.iter().map(|face| face.name)) {
            for (index, ability) in (0..).zip(def.abilities_for_face(usize::from(face))) {
                let asks = asked::each_instruction(ability).iter().any(|effect| {
                    matches!(
                        effect,
                        Effect::SacrificeFilter { .. } | Effect::SacrificeOneThen { .. }
                    )
                });
                if !asks {
                    continue;
                }
                let printed_on = RulesFace {
                    card: def.index,
                    face,
                };
                let spell = matches!(ability, AbilityDef::Spell { .. });
                let ability = (!spell).then_some(index);
                let offered = token(3, 0, "Bear", 2, 2);
                let pending = Pending::ChooseCards {
                    player: PlayerId::new(0),
                    options: vec![offered.id],
                    min: 1,
                    max: 1,
                    prompt: ChoicePrompt::Generic,
                    total: None,
                };
                let (view, object) = resolves(name, printed_on, ability, vec![offered]);
                questions.push(PoolQuestion {
                    name,
                    view,
                    pending,
                    note: note(object, printed_on, ability),
                });
            }
        }
    }
    questions
}

/// Both questions of every ability of the pool that sends a creature at
/// something else (CR 508.7), as it resolves over one that attacks its
/// controller: an attacking creature is offered, or a planeswalker of the
/// third player. Which of the two each is stands beside it.
#[must_use]
pub fn reselect_questions() -> Vec<(PoolQuestion, Reselect)> {
    let mut questions = Vec::new();
    for def in baylee_cards::all() {
        for (face, name) in (0..).zip(def.faces.iter().map(|face| face.name)) {
            for (index, ability) in (0..).zip(def.abilities_for_face(usize::from(face))) {
                let reselects = asked::each_instruction(ability).iter().any(|effect| {
                    matches!(
                        effect,
                        Effect::ReselectAttacked {
                            players_only: false,
                            ..
                        }
                    )
                });
                if reselects {
                    let printed_on = RulesFace {
                        card: def.index,
                        face,
                    };
                    questions.extend(reselecting(name, printed_on, index));
                }
            }
        }
    }
    questions
}

fn reselecting(
    name: &'static str,
    printed_on: RulesFace,
    ability: u32,
) -> [(PoolQuestion, Reselect); 2] {
    let (attacker, walker) = (token(3, 1, "Bear", 2, 2), token(4, 2, "Walker", 0, 0));
    [
        (Reselect::Creature, attacker.id),
        (Reselect::Attacked, walker.id),
    ]
    .map(|(about, offered)| {
        let source = source(name, printed_on);
        let object = source.id;
        let asked = PoolQuestion {
            name,
            view: ViewBuilder::new(3)
                .with_battlefield(0, vec![source])
                .with_battlefield(1, vec![attacker.clone()])
                .with_battlefield(2, vec![walker.clone()])
                .with_combat(
                    vec![AttackerView {
                        creature: attacker.id,
                        defending: Defender::Player(PlayerId::new(0)),
                        blocked: false,
                    }],
                    vec![],
                )
                .with_stack(vec![resolving(name, object, printed_on, ability)])
                .build(),
            pending: Pending::ChooseCards {
                player: PlayerId::new(0),
                options: vec![offered],
                min: 0,
                max: 1,
                prompt: ChoicePrompt::Generic,
                total: None,
            },
            note: note(object, printed_on, Some(ability)),
        };
        (asked, about)
    })
}

/// The row of an ability of `source` on the stack.
fn resolving(name: &str, source: ObjectId, printed_on: RulesFace, ability: u32) -> PublicObject {
    let mut row = printed(2, 0, name, 0);
    row.card = None;
    row.rules = None;
    row.stack_item = Some(StackItem::Ability {
        source,
        ability: Some(AbilityRef::new(printed_on.card, ability)),
        text: None,
        rules: Some(printed_on),
        token: None,
    });
    row
}

/// What the engine says beside a question of `object` while it resolves.
fn note(object: ObjectId, printed_on: RulesFace, ability: Option<u32>) -> DecisionNote {
    DecisionNote {
        source: Some(object),
        printed: Some((printed_on.card, printed_on.face)),
        ability,
        whole_spell: ability.is_none(),
        done: Some(0),
        ..DecisionNote::default()
    }
}

/// `source` printed on `printed_on` asks for one of `offered`: its ability at
/// `ability`, or the spell itself.
fn question(
    name: &'static str,
    printed_on: RulesFace,
    ability: Option<u32>,
    offered: &[usize],
) -> PoolQuestion {
    let (view, object) = resolves(name, printed_on, ability, Vec::new());
    PoolQuestion {
        name,
        view,
        pending: Pending::ChooseCastMode {
            player: PlayerId::new(0),
            object,
            options: modes(offered.iter().copied()),
        },
        note: note(object, printed_on, ability),
    }
}

/// The table while an ability of `source`, or the spell itself, resolves
/// beside `others`, and the object it is.
fn resolves(
    name: &str,
    printed_on: RulesFace,
    ability: Option<u32>,
    mut others: Vec<PublicObject>,
) -> (PlayerView, ObjectId) {
    let mut source = source(name, printed_on);
    let object = source.id;
    let stack = if let Some(index) = ability {
        others.push(source);
        resolving(name, object, printed_on, index)
    } else {
        source.stack_item = Some(StackItem::Spell);
        source
    };
    let view = ViewBuilder::new(2)
        .with_battlefield(0, others)
        .with_stack(vec![stack])
        .build();
    (view, object)
}

fn source(name: &str, printed_on: RulesFace) -> PublicObject {
    let mut object = printed(1, 0, name, 0);
    object.card = object.card.map(|card| CardIdentity {
        index: printed_on.card,
        face: printed_on.face,
        ..card
    });
    object.rules = Some(printed_on);
    object
}

/// `of` as the engine numbers modes.
pub(super) fn modes(of: impl IntoIterator<Item = usize>) -> Vec<CastModeDesc> {
    (0..)
        .zip(of)
        .map(|(index, mode)| CastModeDesc {
            index,
            kind: CastModeKind::Mode(mode),
            cost: ManaCost::ZERO,
        })
        .collect()
}
