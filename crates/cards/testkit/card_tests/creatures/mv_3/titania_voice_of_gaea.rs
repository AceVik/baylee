//! `cards/creatures/mv_3/titania_voice_of_gaea.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// Four lands in the graveyard, Argoth on the table: the meld counts lands
/// and brings the four back tapped.
#[test]
fn with_argoth_and_four_dead_lands_it_melds_at_upkeep() {
    let mut e = kit::game_now(
        SEED,
        &[
            card_index("42bccda5-1754-4619-b94f-7a72f934a718"),
            index::ARGOTH_SANCTUM_OF_NATURE,
            index::FOREST,
        ],
        &[],
        &[index::ISLAND, index::SWAMP, index::PLAINS, index::MOUNTAIN],
        &[],
    );
    for land in [index::ISLAND, index::SWAMP, index::PLAINS, index::MOUNTAIN] {
        kit::into_graveyard(&mut e, P0, land);
    }
    kit::next_main(&mut e, P0);
    let board = e.state().zones.list(ZoneLocation::Battlefield).clone();
    assert_eq!(board.len(), 6, "Titania, Gaea Incarnate and five lands");
    let titania = *board
        .iter()
        .find(|id| types(&e, **id).contains(TypeSet::CREATURE))
        .unwrap();
    assert_eq!(pt(&e, titania), (5, 5));
    let land = *board.iter().find(|id| **id != titania).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Green, 4)]);
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        unreachable!()
    };
    let (source, ability_index) = *legal
        .abilities
        .iter()
        .find(|(id, _)| *id == titania)
        .expect("{3}{G} is offered");
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source,
            ability_index,
        },
    )
    .unwrap();
    kit::aim(&mut e, &[land], &[]);
    kit::settle(&mut e);
    assert_eq!(pt(&e, land), (4, 4));
    assert!(types(&e, land).contains(TypeSet::LAND.union(TypeSet::CREATURE)));
    assert_eq!(pt(&e, titania), (5, 5), "the land and not Titania");
}
