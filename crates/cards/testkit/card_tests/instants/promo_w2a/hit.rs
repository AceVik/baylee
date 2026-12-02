//! `cards/2006/src/dis/hit.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_engine::turn::Step;

// oracle_id = "2554a591-8592-4a9f-a4dc-eb9a7e6dc3eb"
fn hit() -> CardIndex {
    card_index("2554a591-8592-4a9f-a4dc-eb9a7e6dc3eb")
}

/// Hit ({1}{B}{R}): target player sacrifices an artifact or creature of their
/// choice (ignoring enchantments) and takes damage equal to its mana value.
#[test]
fn hit_forces_artifact_or_creature_sacrifice_and_deals_its_mv() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::SERRA_ANGEL, index::SOL_RING, index::GLORIOUS_ANTHEM],
        &[hit()],
        &[],
    );
    let angel = lk::obj(&engine, P1, index::SERRA_ANGEL);
    let ring = lk::obj(&engine, P1, index::SOL_RING);
    let anthem = lk::obj(&engine, P1, index::GLORIOUS_ANTHEM);

    lk::float(
        &mut engine,
        P0,
        &[
            (ManaColor::Black, 1),
            (ManaColor::Red, 1),
            (ManaColor::Colorless, 1),
        ],
    );
    cast_split_face(&mut engine, P0, hit(), 0);
    choose_player_or_target(&mut engine, P1);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards {
        player, options, ..
    } = engine.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!(player, P1, "target player chooses what to sacrifice");
    assert!(options.contains(&angel) && options.contains(&ring));
    assert!(
        !options.contains(&anthem),
        "enchantment is neither artifact nor creature"
    );
    choose_objects(&mut engine, &[angel]);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, angel), Zone::Graveyard);
    assert_eq!(
        lk::life(&engine, P1),
        15,
        "Serra Angel (MV 5) deals 5 damage to P1"
    );
}

/// Run ({3}{R}{G}): attacking creatures you control get +1/+0 until end of turn
/// for each other attacking creature; non-attacking creatures are unaffected.
#[test]
fn run_pumps_attackers_for_each_other_attacking_creature() {
    let mut engine = lk::game(
        SEED,
        &[
            index::GRIZZLY_BEARS,
            index::SAVANNAH_LIONS,
            index::HILL_GIANT,
            index::LLANOWAR_ELVES,
        ],
        &[],
        &[hit()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&engine, P0, index::SAVANNAH_LIONS);
    let giant = lk::obj(&engine, P0, index::HILL_GIANT);
    let elves = lk::obj(&engine, P0, index::LLANOWAR_ELVES);

    let _ = lk::attackers_offered(&mut engine);
    engine
        .apply(
            P0,
            PlayerAction::DeclareAttackers {
                attackers: vec![
                    (bears, Defender::Player(P1)),
                    (lions, Defender::Player(P1)),
                    (giant, Defender::Player(P1)),
                ],
            },
        )
        .expect("declare three attackers");
    assert_eq!(engine.state().turn.step, Step::DeclareAttackers);

    lk::float(
        &mut engine,
        P0,
        &[
            (ManaColor::Red, 1),
            (ManaColor::Green, 1),
            (ManaColor::Colorless, 3),
        ],
    );
    cast_split_face(&mut engine, P0, hit(), 1);
    lk::settle(&mut engine);

    assert_eq!(pt(&engine, bears), (4, 2), "3 attackers -> +2/+0 on Bears");
    assert_eq!(pt(&engine, lions), (4, 1), "3 attackers -> +2/+0 on Lions");
    assert_eq!(pt(&engine, giant), (5, 3), "3 attackers -> +2/+0 on Giant");
    assert_eq!(
        pt(&engine, elves),
        (1, 1),
        "non-attacking creature is unaffected"
    );
}
