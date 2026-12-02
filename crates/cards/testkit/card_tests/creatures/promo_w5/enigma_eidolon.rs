//! `dis/enigma_eidolon.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn enigma_eidolon() -> CardIndex {
    card_index("4489a526-0e07-4d37-9e83-628f7eb256c6")
}

/// `{U}`, Sacrifice mills target player for 3, and casting a multicolored spell
/// returns it from graveyard to hand while a monocolored spell does not.
#[test]
fn enigma_eidolon_mills_three_and_recurs_on_multicolored_spell() {
    let mut e = lk::game(
        SEED,
        &[enigma_eidolon()],
        &[],
        &[grizzly_bears(), index::WATCHWOLF],
        &[],
    );
    let lib_before = library_size(&e, lk::P1);

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    lk::use_ability(&mut e, lk::P0, enigma_eidolon(), 0, &[], &[lk::P1]);
    assert_eq!(library_size(&e, lk::P1), lib_before - 3);
    assert!(in_graveyard(&e, lk::P0, enigma_eidolon()).is_some());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 3), (ManaColor::White, 1)],
    );
    lk::cast_at(&mut e, lk::P0, grizzly_bears(), &[], &[]);
    assert!(in_graveyard(&e, lk::P0, enigma_eidolon()).is_some());

    cast_with_floating(&mut e, lk::P0, index::WATCHWOLF);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);
    assert!(in_hand(&e, lk::P0, enigma_eidolon()).is_some());
}
