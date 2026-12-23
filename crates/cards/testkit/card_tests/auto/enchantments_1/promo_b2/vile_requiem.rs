//! Vile Requiem (USG #167), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "At the beginning of your upkeep, you may put a verse counter on this
/// enchantment. {1}{B}, Sacrifice this enchantment: Destroy up to X target
/// nonblack creatures, where X is the number of verse counters on this
/// enchantment. They can't be regenerated." One counter from the upkeep and
/// one put there: two of the three creatures die, and the black one is no
/// target.
#[test]
fn vile_requiem_destroys_a_nonblack_creature_for_each_verse() {
    let mut e = lk::game_at_with(
        baylee_core::preset::RULES_REVISION,
        SEED,
        &[index::VILE_REQUIEM],
        &[
            gray_ogre(),
            index::GRIZZLY_BEARS,
            index::HILL_GIANT,
            index::SCATHE_ZOMBIES,
        ],
        &[],
        &[],
        |e| lk::yes_no(e, true),
    );
    let requiem = lk::obj(&e, lk::P0, index::VILE_REQUIEM);
    let verses = baylee_cards_dsl::counters::VERSE;
    assert_eq!(e.state().object(requiem).unwrap().counters.get(verses), 1);
    lk::set_counters(&mut e, requiem, verses, 2);
    let [ogre, bears, giant, zombies] = [
        gray_ogre(),
        index::GRIZZLY_BEARS,
        index::HILL_GIANT,
        index::SCATHE_ZOMBIES,
    ]
    .map(|card| lk::obj(&e, lk::P1, card));
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 2)]);
    activate(&mut e, lk::P0, index::VILE_REQUIEM, 0);
    let Pending::ChooseTargets {
        options, min, max, ..
    } = e.pending().clone()
    else {
        panic!("the targets, got {:?}", e.pending());
    };
    assert_eq!((min, max), (0, 2));
    assert!(!options.contains(&zombies));
    lk::aim(&mut e, &[ogre, giant], &[]);
    lk::settle(&mut e);
    for (id, home) in [
        (ogre, Zone::Graveyard),
        (giant, Zone::Graveyard),
        (bears, Zone::Battlefield),
        (zombies, Zone::Battlefield),
        (requiem, Zone::Graveyard),
    ] {
        assert_eq!(lk::zone_of(&e, id), home);
    }
}

/// Below rules revision 6 the card was a stub.
#[test]
fn vile_requiem_had_no_ability_below_revision_6() {
    assert!(lk::offers_no_ability_at(5, index::VILE_REQUIEM));
}
