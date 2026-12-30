//! One question of every kind the engine asks, each with an answer it takes:
//! what a test walks that must hold for every question, and not only for the
//! ones somebody thought of.

use baylee_cards_dsl::CounterKind;
use baylee_core::ids::{
    CardIndex, DamageSourceRef, Defender, ObjectId, PlayerId, SourceChoiceId, SubtypeId,
};
use baylee_core::mana::{ManaColor, ManaCost};
use baylee_core::types::{SupertypeSet, TypeSet};
use baylee_engine::choice::{
    ArrangePile, ArrangePlace, ArrangePrompt, BlockOption, CastModeDesc, CastModeKind,
    ChoicePrompt, DamageChoiceId, DamageEffectKind, DamageEffectOption, DamagePartView,
    LegalActions, ManaAbilityChoice, ManaChoiceId, NumberPrompt, Pending, PlayerAction,
    TargetPrompt, YesNoPrompt,
};
use baylee_engine::event::DamageTarget;
use baylee_engine::win::{EndReason, GameResult};

/// A question, the name of its kind and an answer it takes.
#[derive(Clone, Debug)]
pub struct Asked {
    /// [`kind_of`] this question.
    pub kind: &'static str,
    /// The question.
    pub question: Pending,
    /// An answer to it; `None` for a game that is over, which takes none.
    pub answer: Option<PlayerAction>,
}

/// How many kinds of question there are. A new one is counted here once
/// [`kind_of`] names it and [`every_question`] asks it.
pub const KINDS: usize = 25;

/// The name of a question's kind.
#[must_use]
pub const fn kind_of(question: &Pending) -> &'static str {
    match question {
        Pending::ChooseManaAbility { .. } => "ChooseManaAbility",
        Pending::ChooseDamageSource { .. } => "ChooseDamageSource",
        Pending::ChooseDamageEffect { .. } => "ChooseDamageEffect",
        Pending::AllocatePrevention { .. } => "AllocatePrevention",
        Pending::Mulligan { .. } => "Mulligan",
        Pending::MulliganBottom { .. } => "MulliganBottom",
        Pending::Priority { .. } => "Priority",
        Pending::ChooseAttackers { .. } => "ChooseAttackers",
        Pending::ChooseBlockers { .. } => "ChooseBlockers",
        Pending::DiscardChoice { .. } => "DiscardChoice",
        Pending::LegendChoice { .. } => "LegendChoice",
        Pending::ChooseCards { .. } => "ChooseCards",
        Pending::ChooseTargets { .. } => "ChooseTargets",
        Pending::ChooseSubtype { .. } => "ChooseSubtype",
        Pending::ChooseCardName { .. } => "ChooseCardName",
        Pending::ChooseCardType { .. } => "ChooseCardType",
        Pending::ChooseColor { .. } => "ChooseColor",
        Pending::YesNo { .. } => "YesNo",
        Pending::ChooseCastMode { .. } => "ChooseCastMode",
        Pending::ChooseNumber { .. } => "ChooseNumber",
        Pending::ChoosePlayer { .. } => "ChoosePlayer",
        Pending::Arrange { .. } => "Arrange",
        Pending::ChoosePile { .. } => "ChoosePile",
        Pending::GameOver(_) => "GameOver",
        Pending::ChooseCounterKind { .. } => "ChooseCounterKind",
    }
}

/// One question of every kind, asked of `player`, about the cards `cards`
/// names (at least two; `player`'s opponent is seat 1, or seat 0 for any
/// other).
///
/// # Panics
/// With fewer than two cards.
#[must_use]
#[allow(clippy::too_many_lines)] // one entry per kind
pub fn every_question(player: PlayerId, cards: &[ObjectId]) -> Vec<Asked> {
    let [first, second, ..] = *cards else {
        panic!("two cards to ask about");
    };
    let other = PlayerId::new(u8::from(player == PlayerId::new(0)));
    let source = DamageSourceRef {
        object: first,
        version: 1,
    };
    let step = DamageChoiceId { batch: 1, step: 1 };
    let shield = DamageEffectOption {
        id: 0,
        source: Some(first),
        ability: None,
        controller: player,
        kind: DamageEffectKind::PreventNext { remaining: 2 },
        parts: vec![0],
    };
    let damage = vec![DamagePartView {
        id: 0,
        source: second,
        recipient: DamageTarget::Player(player),
        amount: 3,
        is_combat: false,
        preventable: true,
    }];
    let objects = |objects: Vec<ObjectId>| Some(PlayerAction::ChooseObjects { objects });
    let questions: Vec<(Pending, Option<PlayerAction>)> = vec![
        (
            Pending::ChooseManaAbility {
                player,
                choice: ManaChoiceId { source, step: 1 },
                options: vec![ManaAbilityChoice {
                    source,
                    ability_index: None,
                }],
            },
            Some(PlayerAction::ChooseManaAbility {
                choice: ManaChoiceId { source, step: 1 },
                source,
                ability_index: None,
            }),
        ),
        (
            Pending::ChooseDamageSource {
                player,
                choice: SourceChoiceId::new(1),
                options: vec![source],
            },
            Some(PlayerAction::ChooseDamageSource {
                choice: SourceChoiceId::new(1),
                source,
            }),
        ),
        (
            Pending::ChooseDamageEffect {
                player,
                choice: step,
                damage: damage.clone(),
                options: vec![shield.clone()],
            },
            Some(PlayerAction::ChooseDamageEffect {
                choice: step,
                effect: 0,
            }),
        ),
        (
            Pending::AllocatePrevention {
                player,
                choice: step,
                effect: shield,
                damage,
                total: 2,
            },
            Some(PlayerAction::AllocatePrevention {
                choice: step,
                allocation: vec![(0, 2)],
            }),
        ),
        (
            Pending::Mulligan {
                player,
                taken: 0,
                next_is_free: false,
                can_take: true,
            },
            Some(PlayerAction::MulliganKeep),
        ),
        (
            Pending::MulliganBottom { player, count: 1 },
            objects(vec![first]),
        ),
        (
            Pending::Priority {
                player,
                legal: Box::new(LegalActions {
                    can_pass: true,
                    castable: vec![first],
                    ..LegalActions::default()
                }),
            },
            Some(PlayerAction::PassPriority),
        ),
        (
            Pending::ChooseAttackers {
                player,
                attackers: vec![first, second],
                defenders: vec![Defender::Player(other)],
                required: Vec::new(),
                alone: Vec::new(),
                minimum_required: None,
                limits: Vec::new(),
            },
            Some(PlayerAction::DeclareAttackers {
                attackers: vec![(first, Defender::Player(other))],
            }),
        ),
        (
            Pending::ChooseBlockers {
                player,
                attacker: other,
                blockers: vec![BlockOption {
                    blocker: first,
                    attackers: vec![second],
                }],
                capacity: Vec::new(),
                obeying: Vec::new(),
                demands: Vec::new(),
                bounds: Vec::new(),
            },
            Some(PlayerAction::DeclareBlockers {
                blockers: vec![(first, second)],
            }),
        ),
        (
            Pending::DiscardChoice { player, count: 1 },
            objects(vec![first]),
        ),
        (
            Pending::LegendChoice {
                player,
                options: vec![first, second],
            },
            objects(vec![first]),
        ),
        (
            Pending::ChooseCards {
                player,
                options: cards.to_vec(),
                min: 0,
                max: 2,
                prompt: ChoicePrompt::SearchLibrary,
                total: None,
            },
            objects(vec![first]),
        ),
        (
            Pending::ChooseTargets {
                player,
                options: cards.to_vec(),
                player_options: Vec::new(),
                min: 1,
                max: 2,
                reason: TargetPrompt::Targets,
            },
            Some(PlayerAction::ChooseTargets {
                objects: vec![first],
                players: Vec::new(),
            }),
        ),
        (
            Pending::ChooseSubtype {
                player,
                options: vec![SubtypeId::new(1), SubtypeId::new(2)],
            },
            Some(PlayerAction::ChooseSubtype(SubtypeId::new(1))),
        ),
        (
            Pending::ChooseCardName {
                player,
                types: TypeSet::EMPTY,
                excluded_types: TypeSet::EMPTY,
                excluded_supertypes: SupertypeSet::EMPTY,
            },
            Some(PlayerAction::ChooseCardName {
                card: CardIndex::new(1),
                face: 0,
            }),
        ),
        (
            Pending::ChooseCardType {
                player,
                options: vec![TypeSet::CREATURE, TypeSet::LAND],
            },
            Some(PlayerAction::ChooseCardType(TypeSet::LAND)),
        ),
        (
            Pending::ChooseColor {
                player,
                options: vec![ManaColor::Red, ManaColor::Green],
            },
            Some(PlayerAction::ChooseColor(ManaColor::Red)),
        ),
        (
            Pending::YesNo {
                player,
                prompt: YesNoPrompt::DrawOffer { proposer: other },
                source: None,
            },
            Some(PlayerAction::YesNo(false)),
        ),
        (
            Pending::ChooseCastMode {
                player,
                object: first,
                options: vec![CastModeDesc {
                    index: 0,
                    kind: CastModeKind::Normal,
                    cost: ManaCost::default(),
                }],
            },
            Some(PlayerAction::ChooseMode(0)),
        ),
        (
            Pending::ChooseNumber {
                player,
                min: 0,
                max: 5,
                reason: NumberPrompt::X,
            },
            Some(PlayerAction::ChooseNumber(3)),
        ),
        (
            Pending::ChoosePlayer {
                player,
                options: vec![player, other],
            },
            Some(PlayerAction::ChoosePlayer(other)),
        ),
        (
            Pending::Arrange {
                player,
                cards: vec![first, second],
                piles: vec![ArrangePile::all_of(ArrangePlace::LibraryTop, 2)],
                prompt: ArrangePrompt::Order,
            },
            Some(PlayerAction::Arrange {
                piles: vec![vec![second, first]],
            }),
        ),
        (
            Pending::ChoosePile {
                player,
                piles: vec![vec![first], vec![second]],
                label: None,
            },
            Some(PlayerAction::ChooseMode(1)),
        ),
        (
            Pending::GameOver(GameResult {
                winner: None,
                reason: EndReason::Draw,
            }),
            None,
        ),
        (
            Pending::ChooseCounterKind {
                player,
                choices: vec![CounterKind::P1P1, CounterKind::Loyalty],
            },
            Some(PlayerAction::ChooseCounterKind(CounterKind::P1P1)),
        ),
    ];
    questions
        .into_iter()
        .map(|(question, answer)| Asked {
            kind: kind_of(&question),
            question,
            answer,
        })
        .collect()
}
