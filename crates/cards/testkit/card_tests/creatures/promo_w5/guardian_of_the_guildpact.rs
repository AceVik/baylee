//! `dis/guardian_of_the_guildpact.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn guardian_of_the_guildpact() -> CardIndex {
    card_index("20822aa7-5f84-442d-add3-b56167e6eb38")
}

/// Protection from monocolored prevents monocolored blockers and targeting spells,
/// while multicolored blockers and spells affect it normally.
#[test]
fn guardian_of_the_guildpact_has_protection_from_monocolored() {
    let mut e = lk::game(
        SEED,
        &[guardian_of_the_guildpact()],
        &[grizzly_bears(), index::WATCHWOLF],
        &[],
        &[lightning_bolt(), index::LIGHTNING_HELIX],
    );
    let guardian = lk::obj(&e, lk::P0, guardian_of_the_guildpact());
    let bear = lk::obj(&e, lk::P1, grizzly_bears());
    let wolf = lk::obj(&e, lk::P1, index::WATCHWOLF);

    e.apply(lk::P0, PlayerAction::PassPriority).unwrap();
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P1, lightning_bolt());
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected target choice, got {:?}", e.pending());
    };
    assert!(
        !options.contains(&guardian),
        "monocolored spell cannot target Guardian of the Guildpact"
    );
    lk::aim(&mut e, &[], &[lk::P0]);
    lk::settle(&mut e);

    let offer = lk::attack(&mut e, &[guardian]);
    assert!(!lk::may_block(&offer, bear, guardian));
    assert!(lk::may_block(&offer, wolf, guardian));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);

    e.apply(lk::P0, PlayerAction::PassPriority).unwrap();
    lk::float(
        &mut e,
        lk::P1,
        &[(ManaColor::Red, 1), (ManaColor::White, 1)],
    );
    lk::cast_at(&mut e, lk::P1, index::LIGHTNING_HELIX, &[guardian], &[]);
    assert_eq!(lk::zone_of(&e, guardian), Zone::Graveyard);
}
