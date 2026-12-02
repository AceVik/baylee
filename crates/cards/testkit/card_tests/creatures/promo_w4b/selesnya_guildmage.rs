//! `crates/cards/sets/2005/src/psal/selesnya_guildmage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::index;
use baylee_core::generated::subtypes;

fn selesnya_guildmage() -> CardIndex {
    card_index("8fbdca3a-7aa3-4b5a-98d7-9168856045ac")
}

/// Selesnya Guildmage ({G/W}{G/W} 2/2 Elf Wizard):
/// "{3}{G}: Create a 1/1 green Saproling creature token."
/// "{3}{W}: Creatures you control get +1/+1 until end of turn."
#[test]
fn selesnya_guildmage_casts_with_hybrid_makes_saproling_and_pumps_team() {
    let mut e = lk::game(
        SEED,
        &[],
        &[index::GRIZZLY_BEARS],
        &[selesnya_guildmage()],
        &[],
    );
    let their_bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);

    // Hybrid {G/W}{G/W} can be paid with {W}{W}.
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 2)]);
    lk::cast_at(&mut e, lk::P0, selesnya_guildmage(), &[], &[]);
    let guildmage = lk::obj(&e, lk::P0, selesnya_guildmage());

    // Ability 0: {3}{G} creates a 1/1 green Saproling creature token.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 3)],
    );
    lk::use_ability(&mut e, lk::P0, selesnya_guildmage(), 0, &[], &[]);
    let saproling = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|id| {
            e.state().object(*id).is_some_and(|o| {
                o.controller == lk::P0
                    && o.card.is_none()
                    && o.characteristics()
                        .subtypes
                        .contains(subtypes::creature::SAPROLING)
            })
        })
        .expect("Saproling token created");
    assert_eq!(pt(&e, saproling), (1, 1));
    assert_eq!(
        e.state()
            .object(saproling)
            .unwrap()
            .characteristics()
            .colors,
        ColorSet::of(Color::Green)
    );

    // Ability 1: {3}{W} gives creatures you control +1/+1 until EOT.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 3)],
    );
    lk::use_ability(&mut e, lk::P0, selesnya_guildmage(), 1, &[], &[]);
    assert_eq!(pt(&e, guildmage), (3, 3));
    assert_eq!(pt(&e, saproling), (2, 2));
    assert_eq!(
        pt(&e, their_bears),
        (2, 2),
        "opponent's creatures unaffected"
    );

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, guildmage), (2, 2));
    assert_eq!(pt(&e, saproling), (1, 1));
}
