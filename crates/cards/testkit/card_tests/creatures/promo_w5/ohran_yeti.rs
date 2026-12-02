//! `csp/ohran_yeti.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn ohran_yeti() -> CardIndex {
    card_index("e606cba7-7e3c-4834-b2cd-56e51cedccb7")
}

/// `{2}{S}` requires snow mana and grants first strike until end of turn only to
/// a target snow creature.
#[test]
fn ohran_yeti_requires_snow_mana_and_grants_first_strike_to_snow_creature() {
    let mut e = lk::game(
        SEED,
        &[ohran_yeti(), grizzly_bears(), index::SNOW_COVERED_MOUNTAIN],
        &[],
        &[],
        &[],
    );
    let yeti = lk::obj(&e, lk::P0, ohran_yeti());
    let bear = lk::obj(&e, lk::P0, grizzly_bears());
    let snow_mtn = lk::obj(&e, lk::P0, index::SNOW_COVERED_MOUNTAIN);

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 3)]);
    assert!(
        !lk::offered(&e, ohran_yeti(), lk::P0, 0),
        "non-snow mana alone cannot pay {{2}}{{S}}"
    );

    e.apply(
        lk::P0,
        PlayerAction::ActivateManaAbility { source: snow_mtn },
    )
    .unwrap();
    assert!(lk::offered(&e, ohran_yeti(), lk::P0, 0));

    activate(&mut e, lk::P0, ohran_yeti(), 0);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected target choice, got {:?}", e.pending());
    };
    assert!(options.contains(&yeti));
    assert!(
        !options.contains(&bear),
        "non-snow creature is not a legal target"
    );
    lk::aim(&mut e, &[yeti], &[]);
    lk::settle(&mut e);
    assert!(keywords(&e, yeti).contains(KeywordSet::FIRST_STRIKE));
}
