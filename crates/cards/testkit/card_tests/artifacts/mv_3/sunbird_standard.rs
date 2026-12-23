//! Sunbird Standard, played: a bird of as many colors as went into it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("c69742bf-f0f5-4216-a602-c21f9c5a6501")
}

/// The Effigy, made of a green creature, a white and blue one's card and a
/// land; a second green card changes nothing.
fn effigy() -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = kit::game_now(
        SEED,
        &[
            card(),
            index::GRIZZLY_BEARS,
            index::LLANOWAR_ELVES,
            forest(),
        ],
        &[],
        &[index::LIGHTNING_HELIX],
        &[],
    );
    let standard = kit::obj(&e, P0, card());
    let helix = kit::into_graveyard(&mut e, P0, index::LIGHTNING_HELIX);
    let materials = [
        kit::obj(&e, P0, index::GRIZZLY_BEARS),
        kit::obj(&e, P0, index::LLANOWAR_ELVES),
        kit::obj(&e, P0, forest()),
        helix,
    ];
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 5)]);
    activate(&mut e, P0, card(), 1);
    let (_, offer) = kit::card_choice(&mut e);
    assert_eq!(offer.len(), 4, "everything but the Standard itself");
    kit::choose(&mut e, &materials);
    kit::settle(&mut e);
    (e, standard)
}

#[test]
fn the_standard_makes_one_mana_of_any_color() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    activate(&mut e, P0, card(), 0);
    let Pending::ChooseColor { player, options } = e.pending().clone() else {
        panic!("a color is asked for, got {:?}", e.pending());
    };
    assert_eq!((player, options.len()), (P0, 5));
    e.apply(P0, PlayerAction::ChooseColor(ManaColor::Blue))
        .unwrap();
    assert_eq!(kit::pool_of(&e, P0, ManaColor::Blue), 1);
}

#[test]
fn the_effigy_counts_colors_once_each() {
    let (e, effigy) = effigy();
    assert_eq!(e.state().object(effigy).unwrap().face_index, 1);
    assert_eq!(pt(&e, effigy), (3, 3), "red, green and white");
    let has = keywords(&e, effigy);
    for keyword in [KeywordSet::FLYING, KeywordSet::VIGILANCE, KeywordSet::HASTE] {
        assert!(has.contains(keyword));
    }
}

/// It has haste, so it taps at once: one mana of each color, unasked.
#[test]
fn it_taps_for_one_mana_of_each_of_those_colors() {
    let (mut e, _) = effigy();
    activate(&mut e, P0, card(), 1);
    assert!(
        matches!(e.pending(), Pending::Priority { .. }),
        "nothing to choose"
    );
    let pool = [
        ManaColor::White,
        ManaColor::Blue,
        ManaColor::Black,
        ManaColor::Red,
        ManaColor::Green,
    ]
    .map(|color| kit::pool_of(&e, P0, color));
    assert_eq!(pool, [1, 0, 0, 1, 1]);
    assert_eq!(kit::pool_total(&e, P0), 3);
}
