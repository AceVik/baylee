//! `crates/cards/sets/2006/src/gpt/teysa_orzhov_scion.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::index;
use baylee_core::generated::subtypes;

fn teysa_orzhov_scion() -> CardIndex {
    card_index("8191342b-b25e-4c4d-8f69-aee662148ff4")
}

/// Teysa, Orzhov Scion ({1}{W}{B} 2/3 Legendary Human Advisor):
/// "Sacrifice three white creatures: Exile target creature."
/// "Whenever another black creature you control dies, create a 1/1 white
/// Spirit creature token with flying."
#[test]
fn teysa_creates_white_spirit_on_black_death_and_sacs_three_whites_to_exile() {
    let mut e = lk::game(
        SEED,
        &[
            teysa_orzhov_scion(),
            index::LANTERN_KAMI,
            index::LANTERN_KAMI,
            index::TYPHOID_RATS,
        ],
        &[index::LEATHERBACK_BALOTH],
        &[index::LIGHTNING_BOLT],
        &[],
    );
    let kamis = all_on_battlefield(&e, lk::P0, index::LANTERN_KAMI);
    let rats = lk::obj(&e, lk::P0, index::TYPHOID_RATS);
    let baloth = lk::obj(&e, lk::P1, index::LEATHERBACK_BALOTH);

    // Killing another black creature you control (Typhoid Rats) creates a 1/1 white flying Spirit.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[rats], &[]);

    let spirit = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|id| {
            e.state().object(*id).is_some_and(|o| {
                o.controller == lk::P0
                    && o.token.is_some()
                    && o.characteristics()
                        .subtypes
                        .contains(subtypes::creature::SPIRIT)
            })
        })
        .expect("1/1 white Spirit token created");
    assert_eq!(pt(&e, spirit), (1, 1));
    assert_eq!(
        e.state().object(spirit).unwrap().characteristics().colors,
        ColorSet::of(Color::White)
    );
    assert!(keywords(&e, spirit).contains(KeywordSet::FLYING));

    // Ability 0: sacrifice three white creatures (2 Lantern Kami + 1 Spirit token) to exile Baloth.
    activate(&mut e, lk::P0, teysa_orzhov_scion(), 0);
    lk::aim(&mut e, &[baloth], &[]);
    for sac in [kamis[0], kamis[1], spirit] {
        let Pending::ChooseCards { options, .. } = e.pending().clone() else {
            panic!(
                "expected white creature sacrifice choice, got {:?}",
                e.pending()
            );
        };
        assert!(options.contains(&sac));
        e.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![sac] })
            .unwrap();
    }
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, baloth), Zone::Exile);
    // Only Teysa remains -> fewer than 3 white creatures so ability 0 is no longer offered.
    assert!(!lk::offered(&e, teysa_orzhov_scion(), lk::P0, 0));
}
