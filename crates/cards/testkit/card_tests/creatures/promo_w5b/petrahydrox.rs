//! `crates/cards/sets/2006/src/gpt/petrahydrox.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn petrahydrox() -> CardIndex {
    card_index("545c516f-85a4-4a59-8cfa-03da27121a57")
}

/// Petrahydrox ({3}{U/R} 3/3 Weird):
/// "When this creature becomes the target of a spell or ability, return this
/// creature to its owner's hand."
#[test]
fn petrahydrox_bounces_itself_when_targeted_by_spell_or_ability() {
    let mut e = lk::game(
        SEED,
        &[index::PRODIGAL_SORCERER],
        &[],
        &[petrahydrox(), index::LIGHTNING_BOLT],
        &[],
    );

    // Hybrid {3}{U/R} paid with {3}{R}.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 2), (ManaColor::Colorless, 3)],
    );
    lk::cast_at(&mut e, lk::P0, petrahydrox(), &[], &[]);
    let weird = lk::obj(&e, lk::P0, petrahydrox());

    // Targeted by a spell (Lightning Bolt) -> bounces to hand before Bolt resolves.
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[weird], &[]);
    assert_eq!(lk::zone_of(&e, weird), Zone::Hand);

    // Recast using {3}{U} and target with an ability (Prodigal Sorcerer) -> bounces to hand.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 3)],
    );
    lk::cast_at(&mut e, lk::P0, petrahydrox(), &[], &[]);
    let weird2 = lk::obj(&e, lk::P0, petrahydrox());
    lk::use_ability(&mut e, lk::P0, index::PRODIGAL_SORCERER, 0, &[weird2], &[]);
    assert_eq!(lk::zone_of(&e, weird2), Zone::Hand);
}
