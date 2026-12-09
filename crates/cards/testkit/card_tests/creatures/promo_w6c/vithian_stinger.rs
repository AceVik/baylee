//! `cards/sets/2008/src/ala/vithian_stinger.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn vithian_stinger() -> CardIndex {
    card_index("1c329131-bef2-41c6-823a-136c110ff0ad")
}

#[test]
fn vithian_stinger_pings_for_one_and_unearths_with_haste() {
    let mut e = lk::game(
        SEED,
        &[vithian_stinger()],
        &[llanowar_elves()],
        &[vindicate()],
        &[],
    );
    let stinger = lk::obj(&e, lk::P0, vithian_stinger());
    let elf = lk::obj(&e, lk::P1, llanowar_elves());

    lk::use_ability(&mut e, lk::P0, vithian_stinger(), 1, &[elf], &[]);
    assert!(lk::tapped(&e, stinger));
    assert!(in_graveyard(&e, lk::P1, llanowar_elves()).is_some());

    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::White, 1),
            (ManaColor::Black, 2),
            (ManaColor::Red, 2),
        ],
    );
    lk::cast_at(&mut e, lk::P0, vindicate(), &[stinger], &[]);
    assert!(in_graveyard(&e, lk::P0, vithian_stinger()).is_some());

    activate(&mut e, lk::P0, vithian_stinger(), 0);
    lk::settle(&mut e);
    let unearthed = lk::obj(&e, lk::P0, vithian_stinger());
    assert!(keywords(&e, unearthed).contains(KeywordSet::HASTE));
    assert!(!lk::tapped(&e, unearthed));

    lk::use_ability(&mut e, lk::P0, vithian_stinger(), 1, &[], &[lk::P1]);
    assert_eq!(lk::life(&e, lk::P1), 19);

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(lk::zone_of(&e, unearthed), Zone::Exile);
}
