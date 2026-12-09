//! `cards/sets/2008/src/ala/realm_razer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn realm_razer() -> CardIndex {
    card_index("90646d77-9b35-4f87-94ee-255c9f150456")
}

#[test]
fn realm_razer_exiles_all_lands_and_returns_them_tapped_under_owners_control() {
    let mut e = lk::game(
        SEED,
        &[forest(), mountain()],
        &[plains(), grizzly_bears()],
        &[realm_razer(), vindicate()],
        &[],
    );
    let my_forest = lk::obj(&e, lk::P0, forest());
    let my_mountain = lk::obj(&e, lk::P0, mountain());
    let their_plains = lk::obj(&e, lk::P1, plains());

    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Red, 1),
            (ManaColor::Green, 1),
            (ManaColor::White, 4),
        ],
    );
    cast_with_floating(&mut e, lk::P0, realm_razer());
    lk::settle(&mut e);

    let razer = lk::obj(&e, lk::P0, realm_razer());
    assert_eq!(lk::zone_of(&e, my_forest), Zone::Exile);
    assert_eq!(lk::zone_of(&e, my_mountain), Zone::Exile);
    assert_eq!(lk::zone_of(&e, their_plains), Zone::Exile);
    assert!(on_battlefield(&e, lk::P1, grizzly_bears()).is_some());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Black, 2)],
    );
    lk::cast_at(&mut e, lk::P0, vindicate(), &[razer], &[]);

    let ret_forest = on_battlefield(&e, lk::P0, forest()).unwrap();
    let ret_mountain = on_battlefield(&e, lk::P0, mountain()).unwrap();
    let ret_plains = on_battlefield(&e, lk::P1, plains()).unwrap();
    assert!(lk::tapped(&e, ret_forest));
    assert!(lk::tapped(&e, ret_mountain));
    assert!(lk::tapped(&e, ret_plains));
}
