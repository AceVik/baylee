//! Market Gnome, played: it pays when it dies and when it is worked into something else.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("12fa17b2-158e-4d53-897f-81111f912b00")
}

#[test]
fn crafting_with_it_pays_like_its_death() {
    let mut e = kit::game_now(SEED, &[card(), index::OTECLAN_LANDMARK], &[], &[], &[]);
    let gnome = kit::obj(&e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    let hand = kit::cards_in_hand(&e, P0);
    activate(&mut e, P0, index::OTECLAN_LANDMARK, 0);
    if matches!(e.pending(), Pending::ChooseCards { .. }) {
        kit::choose(&mut e, &[gnome]);
    }
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, gnome), Zone::Exile);
    assert_eq!(
        (kit::life(&e, P0), kit::cards_in_hand(&e, P0)),
        (21, hand + 1)
    );
}

#[test]
fn exile_in_any_other_way_pays_nothing() {
    let mut e = kit::game_now(
        SEED,
        &[card(), card()],
        &[],
        &[swords_to_plowshares(), lightning_bolt()],
        &[],
    );
    let gnome = kit::obj(&e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::White, 1), (ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, swords_to_plowshares(), &[gnome], &[]);
    assert_eq!(
        (kit::life(&e, P0), kit::cards_in_hand(&e, P0)),
        (20, 1),
        "exiled, and no craft"
    );
    let other = kit::obj(&e, P0, card());
    kit::cast_at(&mut e, P0, lightning_bolt(), &[other], &[]);
    assert_eq!(
        (kit::life(&e, P0), kit::cards_in_hand(&e, P0)),
        (21, 1),
        "it died"
    );
}
