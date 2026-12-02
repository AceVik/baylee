//! `crates/cards/sets/2005/src/rav/hunted_troll.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::index;
use baylee_core::generated::subtypes;

fn hunted_troll() -> CardIndex {
    card_index("1f789fcf-3df6-45a6-a732-9f43e33718d6")
}

/// Hunted Troll ({2}{G}{G} 8/4 Troll Warrior):
/// "When this creature enters, target opponent creates four 1/1 blue Faerie
/// creature tokens with flying."
/// "{G}: Regenerate this creature."
#[test]
fn hunted_troll_gives_opponent_four_flying_faeries_and_regenerates() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[hunted_troll(), index::LIGHTNING_BOLT, index::LIGHTNING_BOLT],
        &[],
    );

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 2), (ManaColor::Colorless, 2)],
    );
    cast_with_floating(&mut e, lk::P0, hunted_troll());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[], &[lk::P1]);
    lk::settle(&mut e);

    let faeries: Vec<ObjectId> = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|id| {
            e.state().object(*id).is_some_and(|o| {
                o.controller == lk::P1
                    && o.card.is_none()
                    && o.characteristics()
                        .subtypes
                        .contains(subtypes::creature::FAERIE)
            })
        })
        .collect();
    assert_eq!(faeries.len(), 4);
    for f in &faeries {
        assert_eq!(pt(&e, *f), (1, 1));
        assert_eq!(
            e.state().object(*f).unwrap().characteristics().colors,
            ColorSet::of(Color::Blue)
        );
        assert!(keywords(&e, *f).contains(KeywordSet::FLYING));
    }

    // Ability 0: {G} regenerates 8/4 Hunted Troll against 6 lethal damage from two Bolts.
    let troll = lk::obj(&e, lk::P0, hunted_troll());
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 1)]);
    lk::use_ability(&mut e, lk::P0, hunted_troll(), 0, &[], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 2)]);
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[troll], &[]);
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[troll], &[]);
    assert_eq!(lk::zone_of(&e, troll), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, troll), 0);
}
