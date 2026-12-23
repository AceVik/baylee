//! Hiveheart Shaman, played: it finds only a new land type and its Insect counts the types you have.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("c3780529-d47e-48dc-86f6-c1a282c3b656")
}

/// "You may search your library for a basic land card that doesn't share a land type with a land
/// you control": a Forest of yours rules out Forests, an Island across the table rules out nothing.
#[test]
fn it_finds_a_basic_of_a_type_you_lack() {
    let mut e = kit::game_now(SEED, &[card(), forest()], &[island()], &[island()], &[]);
    let shaman = kit::obj(&e, P0, card());
    let filler = kit::top_of(&e, P0, 1)[0];
    let new_type = hand_to_library_top(&mut e, P0, island());
    kit::attackers_offered(&mut e);
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(shaman, Defender::Player(P1))],
        },
    )
    .unwrap();
    let (player, offered) = kit::card_choice(&mut e);
    assert_eq!(player, P0);
    assert!(offered.contains(&new_type), "the Island is a new type");
    assert!(
        !offered.contains(&filler),
        "a Forest shares its type with yours"
    );
    kit::choose(&mut e, &[new_type]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, new_type), Zone::Battlefield);
    assert!(!kit::tapped(&e, new_type), "it enters untapped");
}

/// "Put X +1/+1 counters on it, where X is the number of basic land types among lands you control."
#[test]
fn the_insect_counts_basic_land_types_among_your_lands() {
    let mut e = kit::game_now(
        SEED,
        &[card(), forest(), forest(), island()],
        &[swamp()],
        &[],
        &[],
    );
    kit::float(&mut e, P0, &[(ManaColor::Green, 6)]);
    kit::use_ability(&mut e, P0, card(), 1, &[], &[]);
    let insects = tokens_of(&e, P0);
    assert_eq!(insects.len(), 1);
    assert_eq!(
        pt(&e, insects[0]),
        (3, 3),
        "Forest and Island: two counters"
    );
}
