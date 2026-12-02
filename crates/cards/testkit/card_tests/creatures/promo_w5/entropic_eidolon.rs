//! `dis/entropic_eidolon.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn entropic_eidolon() -> CardIndex {
    card_index("be5f788a-8a2e-447c-9e65-f9fc197ddfc9")
}

/// `{B}`, Sacrifice drains target player for 1 life, and casting a multicolored
/// spell returns it from graveyard to hand while a monocolored spell does not.
#[test]
fn entropic_eidolon_drains_one_and_recurs_on_multicolored_spell() {
    let mut e = lk::game(
        SEED,
        &[entropic_eidolon()],
        &[],
        &[grizzly_bears(), index::WATCHWOLF],
        &[],
    );

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 1)]);
    lk::use_ability(&mut e, lk::P0, entropic_eidolon(), 0, &[], &[lk::P1]);
    assert_eq!(lk::life(&e, lk::P1), 19);
    assert_eq!(lk::life(&e, lk::P0), 21);
    assert!(in_graveyard(&e, lk::P0, entropic_eidolon()).is_some());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 3), (ManaColor::White, 1)],
    );
    lk::cast_at(&mut e, lk::P0, grizzly_bears(), &[], &[]);
    assert!(in_graveyard(&e, lk::P0, entropic_eidolon()).is_some());

    cast_with_floating(&mut e, lk::P0, index::WATCHWOLF);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);
    assert!(in_hand(&e, lk::P0, entropic_eidolon()).is_some());
}
