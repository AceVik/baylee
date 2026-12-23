//! `cards/2021-q2/src/c21/author_of_shadows.rs`, played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use lk::{P0, P1};

fn author_of_shadows() -> CardIndex {
    card_index("8bad4e43-4375-4e7f-897e-d28be72308d7")
}

/// Player 1 has a Kazandu Mammoth, whose other face is a land, and a Forest in
/// the graveyard; player 0 casts the Author and chooses the Mammoth.
#[track_caller]
fn the_author_takes_the_mammoth(revision: u16) -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = lk::game_at(
        revision,
        SEED,
        &[],
        &[],
        &[author_of_shadows()],
        &[index::KAZANDU_MAMMOTH, forest()],
    );
    let mammoth = lk::into_graveyard(&mut e, P1, index::KAZANDU_MAMMOTH);
    let land = lk::into_graveyard(&mut e, P1, forest());
    lk::float(&mut e, P0, &ManaColor::ALL.map(|color| (color, 5)));
    cast_with_floating(&mut e, P0, author_of_shadows());
    lk::resolve_with(&mut e, &[mammoth]);
    for card in [mammoth, land] {
        assert_eq!(lk::zone_of(&e, card), Zone::Exile, "the graveyard is exiled");
    }
    (e, mammoth)
}

/// "You may **cast** that card for as long as it remains exiled, and you may
/// spend mana as though it were mana of any color to cast that spell." Playing
/// the land face is no cast (CR 305.1), so it is not allowed. Below rules
/// revision 6 it was.
#[test]
fn the_exiled_card_may_be_cast_and_its_land_face_may_not_be_played() {
    let land_offered = |e: &Engine<RegistryLookup>, card: ObjectId| {
        let Pending::Priority { player: P0, legal } = e.pending() else {
            panic!("player 0 has priority, got {:?}", e.pending())
        };
        legal.lands.contains(&card)
    };
    let (e, mammoth) = the_author_takes_the_mammoth(5);
    assert!(land_offered(&e, mammoth), "a recorded game keeps its offer");

    let (mut e, mammoth) = the_author_takes_the_mammoth(6);
    assert!(!land_offered(&e, mammoth));

    // Its {1}{G}{G} is paid with white mana.
    lk::next_main(&mut e, P0);
    lk::float(&mut e, P0, &[(ManaColor::White, 3)]);
    e.apply(P0, PlayerAction::CastSpell { card: mammoth })
        .expect("mana of any color casts it");
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, mammoth), Zone::Battlefield);
    assert_eq!(e.state().object(mammoth).unwrap().controller, P0);
}
