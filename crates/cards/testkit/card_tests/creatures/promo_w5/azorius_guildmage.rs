//! `dis/azorius_guildmage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn azorius_guildmage() -> CardIndex {
    card_index("16f61f69-cdde-4b6c-b855-c74db9038ceb")
}

/// `{2}{W}` taps target creature and `{2}{U}` counters target activated ability.
#[test]
fn azorius_guildmage_taps_creatures_and_counters_activated_abilities() {
    let mut e = lk::game(
        SEED,
        &[azorius_guildmage()],
        &[grizzly_bears(), index::PRODIGAL_SORCERER],
        &[],
        &[],
    );
    let bear = lk::obj(&e, lk::P1, grizzly_bears());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 2), (ManaColor::White, 1)],
    );
    lk::use_ability(&mut e, lk::P0, azorius_guildmage(), 0, &[bear], &[]);
    assert!(lk::tapped(&e, bear));

    // Pass priority to P1 so P1 activates Prodigal Sorcerer targeting P0.
    e.apply(lk::P0, PlayerAction::PassPriority).unwrap();
    activate(&mut e, lk::P1, index::PRODIGAL_SORCERER, 0);
    lk::aim(&mut e, &[], &[lk::P0]);
    e.apply(lk::P1, PlayerAction::PassPriority).unwrap();

    let ab_on_stack = *e
        .state()
        .zones
        .list(ZoneLocation::Stack)
        .last()
        .expect("activated ability on stack");
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 2), (ManaColor::Blue, 1)],
    );
    lk::use_ability(&mut e, lk::P0, azorius_guildmage(), 1, &[ab_on_stack], &[]);
    assert_eq!(
        lk::life(&e, lk::P0),
        20,
        "Prodigal Sorcerer's activated ability was countered"
    );
}
