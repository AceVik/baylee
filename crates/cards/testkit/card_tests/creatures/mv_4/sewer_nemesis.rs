//! Sewer Nemesis: as large as the chosen player's graveyard, which each of
//! their spells fills.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("c7f1a49a-cc22-432f-bf3e-50ba61982b87")
}

/// "As this creature enters, choose a player. Sewer Nemesis's power and
/// toughness are each equal to the number of cards in the chosen player's
/// graveyard. Whenever the chosen player casts a spell, that player mills a
/// card."
#[test]
fn the_chosen_players_spells_mill_them_and_make_it_grow() {
    let (bolt, shock, bears) = (index::LIGHTNING_BOLT, index::SHOCK, index::GRIZZLY_BEARS);
    let mut e = kit::game_now(SEED, &[], &[], &[card(), shock], &[bears, bolt]);
    kit::into_graveyard(&mut e, P1, bears);
    kit::float(&mut e, P0, &[(ManaColor::Black, 4)]);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChoosePlayer { .. })
    });
    let Pending::ChoosePlayer { options, .. } = e.pending() else {
        unreachable!()
    };
    assert!(options.contains(&P0), "any player, not just an opponent");
    kit::aim_player(&mut e, P1);
    kit::settle(&mut e);
    let nemesis = kit::obj(&e, P0, card());
    assert_eq!(pt(&e, nemesis), (1, 1));

    // Your own spell mills nobody.
    let size = library_size(&e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, shock, &[], &[P1]);
    assert_eq!((library_size(&e, P0), pt(&e, nemesis)), (size, (1, 1)));

    let size = library_size(&e, P1);
    kit::pass_once(&mut e);
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P1, bolt, &[], &[P0]);
    assert_eq!(library_size(&e, P1), size - 1);
    assert_eq!(pt(&e, nemesis), (3, 3), "the milled card and the Bolt");
}
