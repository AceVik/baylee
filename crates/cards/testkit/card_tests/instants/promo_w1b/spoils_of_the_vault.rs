//! `cards/instants/promo_w1b/spoils_of_the_vault.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};

fn spoils_of_the_vault() -> CardIndex {
    card_index("ef86f861-1fdf-4be0-9497-8adc064af3de")
}

#[test]
fn spoils_of_the_vault_exiles_until_named_card_puts_it_in_hand_and_loses_life() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[
            spoils_of_the_vault(),
            forest(),
            island(),
            grizzly_bears(),
            mountain(),
        ],
        &[],
    );
    let lib = kit::replace_library(
        &mut engine,
        lk::P0,
        &[forest(), island(), grizzly_bears(), mountain()],
    );

    lk::float(&mut engine, lk::P0, &[(ManaColor::Black, 1)]);
    cast_with_floating(&mut engine, lk::P0, spoils_of_the_vault());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCardName { .. })
    });
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseCardName {
                card: grizzly_bears(),
                face: 0,
            },
        )
        .unwrap();
    lk::settle(&mut engine);

    assert_eq!(kit::zone_of(&engine, lib[0]), Zone::Exile);
    assert_eq!(kit::zone_of(&engine, lib[1]), Zone::Exile);
    assert_eq!(kit::zone_of(&engine, lib[2]), Zone::Hand);
    assert_eq!(kit::zone_of(&engine, lib[3]), Zone::Library);
    assert_eq!(lk::life(&engine, lk::P0), 18);
}

#[test]
fn spoils_of_the_vault_not_found_exiles_entire_library_and_loses_equal_life() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[spoils_of_the_vault(), forest(), island(), mountain()],
        &[],
    );
    let lib = kit::replace_library(&mut engine, lk::P0, &[forest(), island(), mountain()]);

    lk::float(&mut engine, lk::P0, &[(ManaColor::Black, 1)]);
    cast_with_floating(&mut engine, lk::P0, spoils_of_the_vault());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCardName { .. })
    });
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseCardName {
                card: grizzly_bears(),
                face: 0,
            },
        )
        .unwrap();
    lk::settle(&mut engine);

    for id in lib {
        assert_eq!(kit::zone_of(&engine, id), Zone::Exile);
    }
    assert!(kit::library_of(&engine, lk::P0).is_empty());
    assert_eq!(lk::life(&engine, lk::P0), 17);
}
