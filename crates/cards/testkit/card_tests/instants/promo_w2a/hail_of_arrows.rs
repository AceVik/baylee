//! `cards/2005/src/sok/hail_of_arrows.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_engine::turn::Step;

// oracle_id = "37429f88-e29b-4b1b-90fd-23a04d703c0a"
fn hail_of_arrows() -> CardIndex {
    card_index("37429f88-e29b-4b1b-90fd-23a04d703c0a")
}

/// Hail of Arrows ({X}{W}): deals X damage divided as you choose among any
/// number of target attacking creatures, ignoring non-attacking creatures.
#[test]
fn hail_of_arrows_divides_x_damage_among_attacking_creatures() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::HILL_GIANT, index::GRIZZLY_BEARS, index::SERRA_ANGEL],
        &[hail_of_arrows()],
        &[],
    );
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);
    let angel = lk::obj(&engine, P1, index::SERRA_ANGEL);

    // Advance to P1's combat; P1 attacks with Hill Giant (3/3) and Grizzly Bears (2/2) only.
    reach_their_main_phase(&mut engine, P1);
    let able = lk::attackers_offered(&mut engine);
    assert!(able.contains(&giant) && able.contains(&bears) && able.contains(&angel));
    engine
        .apply(
            P1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(giant, Defender::Player(P0)), (bears, Defender::Player(P0))],
            },
        )
        .expect("declare two attackers");

    // P1 passes priority in DeclareAttackers so P0 gets priority while they are attacking.
    pass_until(&mut engine, |e| {
        e.state().turn.step == Step::DeclareAttackers
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
    });

    // Cast Hail of Arrows with X = 4 ({4}{W}), dividing 3 to Hill Giant and 1 to Bears.
    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 4)],
    );
    cast_with_floating(&mut engine, P0, hail_of_arrows());
    let Pending::ChooseNumber { player, .. } = engine.pending().clone() else {
        panic!("expected X choice, got {:?}", engine.pending());
    };
    assert_eq!(player, P0);
    engine.apply(P0, PlayerAction::ChooseNumber(4)).unwrap();

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!(
            "expected attacking target choice, got {:?}",
            engine.pending()
        );
    };
    assert!(options.contains(&giant) && options.contains(&bears));
    assert!(
        !options.contains(&angel),
        "non-attacking creature is not a legal target"
    );
    lk::aim(&mut engine, &[giant, bears], &[]);

    // CR 601.2d division prompt for first target (Hill Giant); remainder goes to Bears.
    let Pending::ChooseNumber {
        player, min, max, ..
    } = engine.pending().clone()
    else {
        panic!(
            "expected damage division prompt, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(player, P0);
    assert_eq!(
        (min, max),
        (1, 3),
        "each of 2 targets must receive at least 1"
    );
    engine.apply(P0, PlayerAction::ChooseNumber(3)).unwrap();
    lk::settle(&mut engine);

    assert_eq!(
        lk::zone_of(&engine, giant),
        Zone::Graveyard,
        "3 damage killed Hill Giant"
    );
    assert_eq!(
        lk::zone_of(&engine, bears),
        Zone::Battlefield,
        "1 damage left Grizzly Bears alive"
    );
    assert_eq!(lk::damage_on(&engine, bears), 1);
}
