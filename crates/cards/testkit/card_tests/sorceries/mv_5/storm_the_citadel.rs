//! Storm the Citadel, played: each creature that gets through to a player or a planeswalker breaks something of the defender's.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("bd4810a4-8f86-4d1c-82f1-cbcd7e9479d6")
}

#[test]
fn player_and_planeswalker_both_lose_something() {
    let mut e = kit::game_now(
        SEED,
        &[gray_ogre(), index::GRIZZLY_BEARS, rod_of_ruin()],
        &[rod_of_ruin(), sol_ring()],
        &[card()],
        &[index::JACE_BELEREN],
    );
    kit::next_main(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Blue, 3)]);
    kit::cast_at(&mut e, P1, index::JACE_BELEREN, &[], &[]);
    let jace = kit::obj(&e, P1, index::JACE_BELEREN);
    let [ogre, bears, mine] =
        [gray_ogre(), index::GRIZZLY_BEARS, rod_of_ruin()].map(|c| kit::obj(&e, P0, c));
    let [rod, ring] = [rod_of_ruin(), sol_ring()].map(|c| kit::obj(&e, P1, c));
    kit::next_main(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Green, 5)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert_eq!(pt(&e, ogre), (4, 4));
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![
                (ogre, Defender::Player(P1)),
                (bears, Defender::Planeswalker(jace)),
            ],
        },
    )
    .unwrap();
    for _ in 0..2 {
        let options = pass_until_targets(&mut e, P0);
        assert!(
            !options.contains(&mine),
            "the defending player's only: {options:?}"
        );
        let pick = if options.contains(&rod) { rod } else { ring };
        kit::aim(&mut e, &[pick], &[]);
    }
    kit::settle(&mut e);
    assert_eq!(
        (kit::zone_of(&e, rod), kit::zone_of(&e, ring)),
        (Zone::Graveyard, Zone::Graveyard)
    );
    assert_eq!(kit::zone_of(&e, mine), Zone::Battlefield);
}
