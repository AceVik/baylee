//! `dis/aurora_eidolon.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn aurora_eidolon() -> CardIndex {
    card_index("4fc8a155-4eb8-4b86-8ccc-2569630d3bfa")
}

/// `{W}`, Sacrifice prevents the next 3 damage to any target, and casting a
/// multicolored spell (not a monocolored spell) returns it from graveyard to hand.
#[test]
fn aurora_eidolon_prevents_damage_and_recurs_on_multicolored_spell() {
    let mut e = lk::game(
        SEED,
        &[aurora_eidolon()],
        &[],
        &[lightning_bolt(), grizzly_bears(), index::WATCHWOLF],
        &[],
    );

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Red, 1)],
    );
    lk::use_ability(&mut e, lk::P0, aurora_eidolon(), 0, &[], &[lk::P0]);
    assert!(in_graveyard(&e, lk::P0, aurora_eidolon()).is_some());

    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[], &[lk::P0]);
    assert_eq!(lk::life(&e, lk::P0), 20, "all 3 bolt damage prevented");

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 3), (ManaColor::White, 1)],
    );
    lk::cast_at(&mut e, lk::P0, grizzly_bears(), &[], &[]);
    assert!(
        in_graveyard(&e, lk::P0, aurora_eidolon()).is_some(),
        "monocolored spell does not trigger Eidolon"
    );

    cast_with_floating(&mut e, lk::P0, index::WATCHWOLF);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);
    assert!(in_hand(&e, lk::P0, aurora_eidolon()).is_some());
}
