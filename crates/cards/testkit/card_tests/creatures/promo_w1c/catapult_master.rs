//! `cards/creatures/ons/catapult_master.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn catapult_master() -> CardIndex {
    card_index("02da2145-0edb-44be-8622-360182a8c25a")
}

/// Catapult Master ({3}{W}{W} 3/3 Human Soldier):
/// "Tap five untapped Soldiers you control: Exile target creature."
#[test]
fn catapult_master_taps_five_controlled_soldiers_to_exile_target_creature() {
    let mut e = lk::game(
        SEED,
        &[
            catapult_master(),
            benalish_hero(),
            benalish_hero(),
            benalish_hero(),
        ],
        &[grizzly_bears(), benalish_hero()],
        &[benalish_hero()],
        &[],
    );
    let bears = lk::obj(&e, lk::P1, grizzly_bears());
    let p1_hero = lk::obj(&e, lk::P1, benalish_hero());
    assert!(
        !lk::offered(&e, catapult_master(), lk::P0, 0),
        "four controlled Soldiers are not enough even with an opponent's Soldier"
    );

    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut e, lk::P0, benalish_hero());
    lk::settle(&mut e);

    assert!(lk::offered(&e, catapult_master(), lk::P0, 0));
    activate(&mut e, lk::P0, catapult_master(), 0);
    lk::aim(&mut e, &[bears], &[]);

    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        panic!("expected Soldier tap cost prompt, got {:?}", e.pending());
    };
    assert_eq!(player, lk::P0);
    assert_eq!((min, max), (5, 5));
    assert_eq!(options.len(), 5);
    assert!(!options.contains(&p1_hero));

    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: options.clone(),
        },
    )
    .unwrap();
    lk::settle(&mut e);

    for soldier in options {
        assert!(lk::tapped(&e, soldier));
    }
    assert_eq!(lk::zone_of(&e, bears), Zone::Exile);
}
