//! `cards/creatures/promo_w4/toshiro_umezawa.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn toshiro_umezawa() -> CardIndex {
    card_index("11838086-db2f-4588-ae18-4129c9e2b67d")
}

/// Toshiro Umezawa ({1}{B}{B} 2/2 Legendary Human Samurai):
/// "Bushido 1"
/// "Whenever a creature an opponent controls dies, you may cast target instant
/// card from your graveyard. If that spell would be put into a graveyard, exile
/// it instead."
#[test]
fn toshiro_casts_instant_from_graveyard_on_opponent_creature_death_and_exiles_it() {
    let mut e = lk::game(
        SEED,
        &[toshiro_umezawa()],
        &[llanowar_elves()],
        &[lightning_bolt()],
        &[],
    );
    let toshiro = lk::obj(&e, lk::P0, toshiro_umezawa());
    let opp_elf = lk::obj(&e, lk::P1, llanowar_elves());
    let bolt = in_hand(&e, lk::P0, lightning_bolt()).unwrap();
    assert_eq!(pt(&e, toshiro), (2, 2));

    // Float {R}{R}: spend {R} to Bolt P1's Elf, leaving {R} floating for Toshiro's cast.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 2)]);
    cast_with_floating(&mut e, lk::P0, lightning_bolt());
    lk::aim(&mut e, &[opp_elf], &[]);

    // Bolt resolves (to P0's GY) and kills Elf -> Toshiro triggers targeting Bolt in GY.
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!();
    };
    assert!(options.contains(&bolt));
    lk::aim(&mut e, &[bolt], &[]);

    // On trigger resolution, choose to cast Bolt from graveyard targeting P1.
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        prompt,
        options,
        ..
    } = e.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!(prompt, ChoicePrompt::PlayFromExile);
    assert!(options.contains(&bolt));
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![bolt],
        },
    )
    .unwrap();
    lk::aim(&mut e, &[], &[lk::P1]);
    lk::settle(&mut e);

    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert_eq!(
        lk::life(&e, lk::P1),
        17,
        "recast Lightning Bolt dealt 3 to P1"
    );
    assert_eq!(
        lk::zone_of(&e, bolt),
        Zone::Exile,
        "spell cast via Toshiro is exiled instead of going to graveyard"
    );
}

#[test]
fn toshiro_triggers_bushido_1_when_blocked() {
    let mut e = lk::game(SEED, &[toshiro_umezawa()], &[grizzly_bears()], &[], &[]);
    let toshiro = lk::obj(&e, lk::P0, toshiro_umezawa());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());

    let _offer = lk::attack(&mut e, &[toshiro]);
    lk::block(&mut e, &[(opp_bear, toshiro)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, opp_bear), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, toshiro), Zone::Battlefield);
    assert_eq!(pt(&e, toshiro), (3, 3));
}
