//! `sets/2012/src/rtr/ultimate_price.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn ultimate_price() -> CardIndex {
    card_index("d740453b-d8f8-48d0-8c50-72a7cdb791b5")
}

/// Ultimate Price (`d740453b-d8f8-48d0-8c50-72a7cdb791b5`) — {1}{B} Instant:
/// "Destroy target monocolored creature."
#[test]
fn ultimate_price_targets_only_monocolored_creatures() {
    let mut e = lk::game(
        SEED,
        &[],
        &[
            index::GRIZZLY_BEARS,
            index::LOTLETH_TROLL,
            index::OBSIANUS_GOLEM,
        ],
        &[ultimate_price()],
        &[],
    );
    let bears = lk::obj(&e, P1, index::GRIZZLY_BEARS);
    let troll = lk::obj(&e, P1, index::LOTLETH_TROLL);
    let golem = lk::obj(&e, P1, index::OBSIANUS_GOLEM);

    lk::float(&mut e, P0, &[(ManaColor::Black, 2)]);
    cast_with_floating(&mut e, P0, ultimate_price());

    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected target choice");
    };
    assert!(
        options.contains(&bears),
        "monocolored green creature is legal"
    );
    assert!(
        !options.contains(&troll),
        "multicolored creature is illegal"
    );
    assert!(!options.contains(&golem), "colorless creature is illegal");

    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, troll), Zone::Battlefield);
    assert_eq!(lk::zone_of(&e, golem), Zone::Battlefield);
}
