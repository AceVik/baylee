//! `cards/sets/1999/src/mmq/brawl.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "6d53f58c-6cf3-4ecc-8227-8c264fecc836"
fn brawl() -> CardIndex {
    card_index("6d53f58c-6cf3-4ecc-8227-8c264fecc836")
}

/// `Brawl` ({3}{R}{R}): until end of turn, all creatures gain `{T}: This
/// creature deals damage equal to its power to target creature.`
#[test]
fn brawl_grants_tap_power_damage_ability_to_all_creatures_until_eot() {
    let mut engine = lk::game(
        SEED,
        &[index::HILL_GIANT],
        &[index::GRIZZLY_BEARS, index::OBSIANUS_GOLEM],
        &[brawl()],
        &[],
    );
    let giant = lk::obj(&engine, P0, index::HILL_GIANT);
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);
    let golem = lk::obj(&engine, P1, index::OBSIANUS_GOLEM);

    lk::float(&mut engine, P0, &[(ManaColor::Red, 5)]);
    lk::cast_at(&mut engine, P0, brawl(), &[], &[]);

    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        panic!("expected priority, got {:?}", engine.pending());
    };
    let &(_, giant_slot) = legal
        .abilities
        .iter()
        .find(|&&(src, _)| src == giant)
        .expect("Hill Giant gained the Brawl ability");
    engine
        .apply(
            P0,
            PlayerAction::ActivateAbility {
                source: giant,
                ability_index: giant_slot,
            },
        )
        .unwrap();
    lk::aim(&mut engine, &[bears], &[]);
    lk::settle(&mut engine);

    assert!(
        lk::tapped(&engine, giant),
        "granted ability tapped Hill Giant"
    );
    assert!(
        in_graveyard(&engine, P1, index::GRIZZLY_BEARS).is_some(),
        "3 damage equal to Hill Giant's power killed the 2/2"
    );

    // Opponent's creatures also gain the ability ("all creatures").
    lk::pass_once(&mut engine);
    let Pending::Priority { player, legal } = engine.pending().clone() else {
        panic!("expected P1 priority, got {:?}", engine.pending());
    };
    assert_eq!(player, P1);
    let &(_, golem_slot) = legal
        .abilities
        .iter()
        .find(|&&(src, _)| src == golem)
        .expect("opponent's Golem also gained the Brawl ability");
    engine
        .apply(
            P1,
            PlayerAction::ActivateAbility {
                source: golem,
                ability_index: golem_slot,
            },
        )
        .unwrap();
    lk::aim(&mut engine, &[giant], &[]);
    lk::settle(&mut engine);

    assert!(
        in_graveyard(&engine, P0, index::HILL_GIANT).is_some(),
        "4 damage equal to Golem's power killed the 3/3"
    );

    reach_their_main_phase(&mut engine, P1);
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        panic!("expected P1 main priority, got {:?}", engine.pending());
    };
    assert!(
        !legal.abilities.iter().any(|&(src, _)| src == golem),
        "granted ability expires at end of turn"
    );
}
