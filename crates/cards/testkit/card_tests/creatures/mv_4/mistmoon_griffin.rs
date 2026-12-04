//! `cards/creatures/mv_4/mistmoon_griffin.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::mana::ManaColor;

const P0: PlayerId = PlayerId::new(0);

fn mistmoon_griffin() -> CardIndex {
    card_index("7fe9d30f-c778-4769-a3ae-3cb48cd23e07")
}

fn lightning_bolt() -> CardIndex {
    card_index("4457ed35-7c10-48c8-9776-456485fdf070")
}

/// Mistmoon Griffin (7fe9d30f-c778-4769-a3ae-3cb48cd23e07) — "Flying", a 2/2.
/// Bolted with no other creature card in its graveyard, it exiles itself.
#[test]
fn mistmoon_griffin_exiles_itself_with_no_other_creature_card_in_its_graveyard() {
    let mut e = lk::game(SEED, &[mistmoon_griffin()], &[], &[lightning_bolt()], &[]);
    let griffin = lk::obj(&e, P0, mistmoon_griffin());
    assert_eq!(pt(&e, griffin), (2, 2));
    assert!(keywords(&e, griffin).contains(KeywordSet::FLYING));

    lk::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, lightning_bolt());
    aim_at(&mut e, P0, griffin);
    lk::settle(&mut e);

    assert!(
        in_graveyard(&e, P0, mistmoon_griffin()).is_none(),
        "the dies trigger exiles it"
    );
    assert_eq!(lk::zone_of(&e, griffin), Zone::Exile);
    assert!(in_graveyard(&e, P0, lightning_bolt()).is_some());
    assert!(on_battlefield(&e, P0, mistmoon_griffin()).is_none());
}
