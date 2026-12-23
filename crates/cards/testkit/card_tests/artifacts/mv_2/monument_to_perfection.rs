//! Monument to Perfection: a basic, Sphere or Locus land from the library,
//! and with nine of different names a 9/9 with indestructible and toxic 9 and
//! nothing else.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("df4bb104-d939-434f-8a1c-e89beda27c90")
}

const NINE: [CardIndex; 9] = [
    index::PLAINS,
    index::ISLAND,
    index::SWAMP,
    index::MOUNTAIN,
    index::FOREST,
    index::CLOUDPOST,
    index::GLIMMERPOST,
    index::THE_AUTONOMOUS_FURNACE,
    index::THE_SEEDCORE,
];

#[test]
fn it_becomes_the_construct_with_nine_names() {
    let mut own = vec![card()];
    own.extend(NINE);
    let mut e = kit::game_now(SEED, &own, &[], &[], &[]);
    let monument = kit::obj(&e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 9)]);
    kit::use_ability(&mut e, P0, card(), 1, &[], &[]);
    assert_eq!(pt(&e, monument), (9, 9));
    let chars = e.state().object(monument).unwrap().characteristics();
    assert!(
        chars
            .types
            .contains(TypeSet::ARTIFACT.union(TypeSet::CREATURE))
    );
    assert!(chars.keywords.contains(KeywordSet::INDESTRUCTIBLE));
    assert!(
        !kit::offered(&e, card(), P0, 0),
        "it lost its own abilities"
    );
    assert!(!kit::offered(&e, card(), P0, 1));
    kit::next_main(&mut e, P0);
    assert_eq!(pt(&e, monument), (9, 9), "for good");
    kit::attack(&mut e, &[monument]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 11);
    assert_eq!(e.state().players[1].poison, 9);
}

/// Eight names and a second Forest are eight names, and Wasteland is neither
/// basic nor a Sphere nor a Locus.
#[test]
fn only_names_of_the_listed_lands_count() {
    let mut own = vec![card(), index::FOREST, index::WASTELAND];
    own.extend(&NINE[..8]);
    let mut e = kit::game_now(SEED, &own, &[], &[], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 6)]);
    assert!(!kit::offered(&e, card(), P0, 1));
    assert!(kit::offered(&e, card(), P0, 0));
}

#[test]
fn it_finds_a_locus() {
    let hand = [index::CLOUDPOST, index::WASTELAND];
    let mut e = kit::game_now(SEED, &[card()], &[], &hand, &[]);
    let post = kit::put_on_top(&mut e, P0, index::CLOUDPOST);
    let wasteland = kit::put_on_top(&mut e, P0, index::WASTELAND);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 3)]);
    activate(&mut e, P0, card(), 0);
    let (_, offered) = kit::card_choice(&mut e);
    assert!(offered.contains(&post));
    assert!(!offered.contains(&wasteland));
    kit::choose(&mut e, &[post]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, post), Zone::Hand);
}
