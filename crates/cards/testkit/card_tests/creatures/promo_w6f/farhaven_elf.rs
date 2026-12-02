//! `cards/creatures/promo_w6f/farhaven_elf.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn farhaven_elf() -> CardIndex {
    card_index("4ce2357f-93e6-40ca-beca-8f4e15adc464")
}

/// Farhaven Elf ({2}{G} 1/1 Elf Druid):
/// "When this creature enters, you may search your library for a basic land
/// card, put it onto the battlefield tapped, then shuffle."
#[test]
fn farhaven_elf_may_search_for_a_basic_land_tapped_or_decline() {
    // Accept the search: puts a basic Forest onto the battlefield tapped.
    let mut e = lk::game(SEED, &[], &[], &[farhaven_elf()], &[]);
    let lib_before = library_size(&e, lk::P0);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 2), (ManaColor::Green, 1)],
    );
    cast_with_floating(&mut e, lk::P0, farhaven_elf());
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!(player, lk::P0);
    let found = options[0];
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![found],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    let elf = lk::obj(&e, lk::P0, farhaven_elf());
    assert_eq!(pt(&e, elf), (1, 1));
    assert_eq!(lk::zone_of(&e, found), Zone::Battlefield);
    assert!(lk::tapped(&e, found), "fetched basic land enters tapped");
    assert_eq!(library_size(&e, lk::P0), lib_before - 1);

    // Decline the optional search: no land enters, library size unchanged.
    let mut e2 = lk::game(SEED, &[], &[], &[farhaven_elf()], &[]);
    let lib_before2 = library_size(&e2, lk::P0);
    lk::float(
        &mut e2,
        lk::P0,
        &[(ManaColor::Colorless, 2), (ManaColor::Green, 1)],
    );
    cast_with_floating(&mut e2, lk::P0, farhaven_elf());
    pass_until(&mut e2, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e2, false);
    lk::settle(&mut e2);

    assert!(lands_of(&e2, lk::P0).is_empty());
    assert_eq!(library_size(&e2, lk::P0), lib_before2);
}
