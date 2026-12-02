//! `crates/cards/sets/2005/src/psal/stalking_vengeance.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn stalking_vengeance() -> CardIndex {
    card_index("5f4ff27f-ebc1-4a86-8b0b-eeea470a25fb")
}

/// Stalking Vengeance ({5}{R}{R} 5/5 Avatar):
/// "Haste."
/// "Whenever another creature you control dies, it deals damage equal to its
/// power to target player or planeswalker."
#[test]
fn stalking_vengeance_has_haste_and_burns_when_another_creature_you_control_dies() {
    let mut e = lk::game(
        SEED,
        &[index::HILL_GIANT],
        &[index::GRIZZLY_BEARS, index::OKO_THIEF_OF_CROWNS],
        &[
            stalking_vengeance(),
            index::LIGHTNING_BOLT,
            index::LIGHTNING_BOLT,
        ],
        &[],
    );
    let my_giant = lk::obj(&e, lk::P0, index::HILL_GIANT);
    let their_bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
    let their_oko = lk::obj(&e, lk::P1, index::OKO_THIEF_OF_CROWNS);

    // Cast Stalking Vengeance -> Haste allows attacking immediately.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 2), (ManaColor::Colorless, 5)],
    );
    lk::cast_at(&mut e, lk::P0, stalking_vengeance(), &[], &[]);
    let vengeance = lk::obj(&e, lk::P0, stalking_vengeance());

    // Kill opponent's creature -> does NOT trigger Stalking Vengeance.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 2)]);
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[their_bears], &[]);
    assert_eq!(lk::life(&e, lk::P1), 20);

    // Kill your own 3/3 Hill Giant -> triggers targeting player or planeswalker; deals 3 to P1.
    lk::announce(
        &mut e,
        lk::P0,
        index::LIGHTNING_BOLT,
        0,
        0,
        &[my_giant],
        &[],
    );
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets {
        options,
        player_options,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert!(
        options.contains(&their_oko),
        "planeswalkers are legal targets"
    );
    assert!(player_options.contains(&lk::P1));
    lk::aim(&mut e, &[], &[lk::P1]);
    lk::settle(&mut e);
    assert_eq!(
        lk::life(&e, lk::P1),
        17,
        "3/3 Hill Giant dealt 3 damage to P1"
    );

    // Haste: Stalking Vengeance attacks the turn it entered for 5 more damage (17 -> 12).
    lk::attack(&mut e, &[vengeance]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 12);
}
