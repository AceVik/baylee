//! `crates/cards/sets/2000/src/pcy/jolrael_empress_of_beasts.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn jolrael_empress_of_beasts() -> CardIndex {
    card_index("7972d118-c105-4b33-8c3b-ec85da538471")
}

/// Discards two cards from hand to finish Jolrael's activation costs.
fn pay_two_discards(e: &mut Engine<RegistryLookup>) {
    for _ in 0..4 {
        match e.pending().clone() {
            Pending::ChooseCards {
                player, options, ..
            } => {
                e.apply(
                    player,
                    PlayerAction::ChooseObjects {
                        objects: vec![options[0]],
                    },
                )
                .unwrap();
            }
            Pending::Priority { .. } => return,
            other => panic!("unexpected pending while discarding two cards: {other:?}"),
        }
    }
    panic!("never finished paying two discard costs");
}

/// Jolrael, Empress of Beasts ({3}{G}{G} 3/3 Legendary Human Spellshaper):
/// "{2}{G}, {T}, Discard two cards: All lands target player controls become
/// 3/3 creatures until end of turn. They're still lands."
#[test]
fn jolrael_empress_of_beasts_animates_only_target_players_lands_until_eot() {
    // Fewer than two cards in hand: ability is not offered.
    let mut e_one = lk::game(
        SEED,
        &[jolrael_empress_of_beasts(), forest()],
        &[],
        &[mountain()],
        &[],
    );
    lk::float(
        &mut e_one,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 2)],
    );
    assert!(
        !lk::offered(&e_one, jolrael_empress_of_beasts(), lk::P0, 0),
        "Jolrael requires two cards in hand to discard"
    );

    // Targeting P0 animates P0's lands as 3/3 Land Creatures until EOT and leaves P1's alone.
    let mut e = lk::game(
        SEED,
        &[jolrael_empress_of_beasts(), forest(), plains()],
        &[island(), swamp()],
        &[mountain(), mountain()],
        &[],
    );
    let jolrael = lk::obj(&e, lk::P0, jolrael_empress_of_beasts());
    let my_forest = lk::obj(&e, lk::P0, forest());
    let my_plains = lk::obj(&e, lk::P0, plains());
    let opp_island = lk::obj(&e, lk::P1, island());
    let opp_swamp = lk::obj(&e, lk::P1, swamp());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 2)],
    );
    activate(&mut e, lk::P0, jolrael_empress_of_beasts(), 0);
    lk::aim(&mut e, &[], &[lk::P0]);
    pay_two_discards(&mut e);
    assert!(lk::tapped(&e, jolrael));
    lk::settle(&mut e);

    for land in [my_forest, my_plains] {
        assert!(types(&e, land).contains(TypeSet::LAND));
        assert!(types(&e, land).contains(TypeSet::CREATURE));
        assert_eq!(pt(&e, land), (3, 3));
    }
    for opp_land in [opp_island, opp_swamp] {
        assert!(types(&e, opp_land).contains(TypeSet::LAND));
        assert!(!types(&e, opp_land).contains(TypeSet::CREATURE));
    }

    // Reverts at end of turn.
    reach_their_main_phase(&mut e, lk::P1);
    assert!(!types(&e, my_forest).contains(TypeSet::CREATURE));
    assert!(!types(&e, my_plains).contains(TypeSet::CREATURE));

    // Targeting P1 animates P1's lands and leaves P0's lands noncreatures.
    let mut e_opp = lk::game(
        SEED,
        &[jolrael_empress_of_beasts(), forest()],
        &[island()],
        &[mountain(), mountain()],
        &[],
    );
    let p0_land = lk::obj(&e_opp, lk::P0, forest());
    let p1_land = lk::obj(&e_opp, lk::P1, island());

    lk::float(
        &mut e_opp,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 2)],
    );
    activate(&mut e_opp, lk::P0, jolrael_empress_of_beasts(), 0);
    lk::aim(&mut e_opp, &[], &[lk::P1]);
    pay_two_discards(&mut e_opp);
    lk::settle(&mut e_opp);

    assert!(types(&e_opp, p1_land).contains(TypeSet::LAND));
    assert!(types(&e_opp, p1_land).contains(TypeSet::CREATURE));
    assert_eq!(pt(&e_opp, p1_land), (3, 3));
    assert!(!types(&e_opp, p0_land).contains(TypeSet::CREATURE));
}
