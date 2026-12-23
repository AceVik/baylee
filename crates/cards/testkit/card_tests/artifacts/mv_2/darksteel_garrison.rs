//! Darksteel Garrison: the fortified land cannot be destroyed and strengthens
//! a creature when it is tapped.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("48bf020e-45b9-4c27-82e0-80d942656a67")
}

/// "Fortified land has indestructible. Whenever fortified land becomes tapped,
/// target creature gets +1/+1 until end of turn."
#[test]
fn the_fortified_land_survives_and_its_tapping_pumps_a_creature() {
    let (forest, bears, rain) = (index::FOREST, index::GRIZZLY_BEARS, index::STONE_RAIN);
    let mut e = kit::game_now(
        SEED,
        &[card(), forest, forest, bears],
        &[forest],
        &[rain],
        &[],
    );
    let lands = all_on_battlefield(&e, P0, forest);
    let theirs = kit::obj(&e, P1, forest);
    let creature = kit::obj(&e, P0, bears);
    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    activate(&mut e, P0, card(), 2);
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        panic!("target land you control: {:?}", e.pending());
    };
    assert!(
        options.contains(&lands[0]) && !options.contains(&theirs),
        "{options:?}"
    );
    kit::aim(&mut e, &lands[..1], &[]);
    kit::settle(&mut e);
    assert!(keywords(&e, lands[0]).contains(KeywordSet::INDESTRUCTIBLE));
    assert!(!keywords(&e, lands[1]).contains(KeywordSet::INDESTRUCTIBLE));

    // The plain land taps for mana and nothing triggers.
    e.apply(P0, PlayerAction::ActivateManaAbility { source: lands[1] })
        .unwrap();
    assert!(stack_is_empty(&e));
    e.apply(P0, PlayerAction::ActivateManaAbility { source: lands[0] })
        .unwrap();
    assert_eq!(pass_until_targets(&mut e, P0), [creature]);
    kit::aim(&mut e, &[creature], &[]);
    kit::settle(&mut e);
    assert_eq!(pt(&e, creature), (3, 3));

    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    kit::cast_at(&mut e, P0, rain, &lands[..1], &[]);
    assert_eq!(kit::zone_of(&e, lands[0]), Zone::Battlefield);
}
