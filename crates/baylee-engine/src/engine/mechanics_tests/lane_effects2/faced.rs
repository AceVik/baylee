//! A choice between two sentences that another player makes for the card:
//! "faces a villainous choice" (CR 701.55), "target opponent may have you".

use super::*;
use baylee_cards_dsl::{MultiPlayerChoice, MultiPlayerChoiceAggregate};

const HOARD: u32 = 99_780;

/// They give up a creature, or they lose 2 life and its controller gains 1.
static HALVES: [&[Effect]; 2] = [
    &[Effect::SacrificeFilter {
        who: PlayerRel::EventPlayer,
        filter: &Filter::CREATURE,
    }],
    &[
        Effect::LoseLife {
            amount: Amount::Fixed(2),
            target: PlayerRel::EventPlayer,
        },
        Effect::gain_life(1),
    ],
];

const fn choice(players: PlayerRel) -> Effect {
    Effect::PlayersChooseMode(MultiPlayerChoice {
        players,
        labels: &["They sacrifice", "They lose 2 life"],
        branches: &HALVES,
        secret: false,
        aggregate: MultiPlayerChoiceAggregate::PerModeChooser,
    })
}

/// Everybody else, one after another; and one player who is a target.
static VILLAIN: &[AbilityDef] = &[
    free(
        &[Effect::ForEachPlayer {
            players: PlayerRel::EachOpponent,
            effects: &[choice(PlayerRel::EventPlayer)],
        }],
        None,
    ),
    free(
        &[choice(PlayerRel::Chosen)],
        Some(TargetReq::one(TargetSpec::AnyOpponent)),
    ),
];

fn table() -> (Bench, ObjectId) {
    let body = card(
        HOARD,
        creature_face("Hoard", "{1}", 1, 1),
        KeywordSet::EMPTY,
        &[],
    );
    let mut engine = bench(
        7600,
        vec![permanent("{0}", VILLAIN), body],
        [
            Seat::with(&[SPELL]),
            Seat::with(&[HOARD]),
            Seat::with(&[HOARD]),
        ],
    );
    to_main(&mut engine, me());
    let source = the(&engine, ZoneLocation::Battlefield, SPELL);
    (engine, source)
}

/// Passes until somebody chooses, and says who.
fn asked(engine: &mut Bench) -> PlayerId {
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseCastMode { .. })
    });
    let Pending::ChooseCastMode {
        player, options, ..
    } = engine.pending()
    else {
        unreachable!()
    };
    assert_eq!(options.len(), 2, "both, also the one that cannot be done");
    *player
}

fn creatures(engine: &Bench, seat: PlayerId) -> usize {
    objects(engine, ZoneLocation::Battlefield, HOARD)
        .into_iter()
        .filter(|id| {
            engine
                .state()
                .object(*id)
                .is_some_and(|o| o.controller == seat)
        })
        .count()
}

/// Each opponent chooses and has it done before the next is asked
/// (CR 701.55d), and who has nothing to sacrifice may still choose to
/// (CR 701.55b).
#[test]
fn every_opponent_faces_the_choice_one_at_a_time() {
    let (mut engine, source) = table();
    let (second, third) = (PlayerId::new(1), PlayerId::new(2));
    activate(&mut engine, me(), source, 0);
    assert_eq!(asked(&mut engine), second);
    engine
        .apply(second, PlayerAction::ChooseMode(0))
        .expect("they sacrifice");
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("which creature, not {:?}", engine.pending())
    };
    engine
        .apply(second, PlayerAction::ChooseObjects { objects: options })
        .expect("their one creature");
    assert_eq!(asked(&mut engine), third);
    assert_eq!(creatures(&engine, second), 0, "done before the next choice");
    assert_eq!(creatures(&engine, third), 1);
    engine
        .apply(third, PlayerAction::ChooseMode(1))
        .expect("they lose life");
    settle(&mut engine, me());
    assert_eq!(
        [
            life(&engine, me()),
            life(&engine, second),
            life(&engine, third)
        ],
        [21, 20, 18]
    );
    activate(&mut engine, me(), source, 0);
    assert_eq!(asked(&mut engine), second);
    engine
        .apply(second, PlayerAction::ChooseMode(0))
        .expect("an option that does nothing");
    assert_eq!(asked(&mut engine), third);
}

/// The target is who chooses, and what follows is about them.
#[test]
fn a_target_chooses_between_the_two_sentences() {
    let (mut engine, source) = table();
    let third = PlayerId::new(2);
    activate(&mut engine, me(), source, 1);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![third],
            },
        )
        .expect("an opponent");
    assert_eq!(asked(&mut engine), third);
    engine
        .apply(third, PlayerAction::ChooseMode(1))
        .expect("they lose life");
    settle(&mut engine, me());
    assert_eq!([life(&engine, me()), life(&engine, third)], [21, 18]);
}
