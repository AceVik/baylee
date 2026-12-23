//! Cosmic Cube (MSH), played.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, zones2_kit as kit};
use baylee_cards_dsl::CounterKind;
use baylee_core::generated::index;

/// "Whenever you attack, look at the top six cards of your library. You may cast
/// a spell from among them with mana value less than or equal to the greatest
/// power among attacking creatures you control without paying its mana cost. Put
/// the rest on the bottom of your library in a random order."
#[test]
fn the_cube_casts_a_spell_as_large_as_the_strongest_attacker() {
    const LIBRARY: [CardIndex; 3] = [index::SHOCK, index::HILL_GIANT, index::GRIZZLY_BEARS];
    for (attackers, take, allowed) in [(1, true, 1), (2, true, 2), (2, false, 2)] {
        let board = [index::COSMIC_CUBE, index::ORNITHOPTER, index::GRIZZLY_BEARS];
        let power_two = index::GRIZZLY_BEARS;
        let mut e = kit::table_now(SEED, &[(&board, &LIBRARY), (&[], &[])]);
        lk::next_main(&mut e, lk::P0);
        let mut spells = LIBRARY.map(|card| lk::put_on_top(&mut e, lk::P0, card));
        spells.reverse();
        let [bears, giant, shock] = spells;
        let top = lk::top_of(&e, lk::P0, 7);
        assert_eq!(top[..3], spells);
        let mut team = vec![lk::obj(&e, lk::P0, index::ORNITHOPTER)];
        if attackers == 2 {
            team.push(lk::obj(&e, lk::P0, power_two));
        } else {
            let state = e.dev_state_mut(lk::P0).expect("the harness may set up");
            let ornithopter = state.object_mut(team[0]).expect("object exists");
            ornithopter.counters.set(CounterKind::P1P1, 1);
            e.refresh_offer();
        }
        kit::charge(&mut e, &team);
        let (asked, options) = kit::answer_offer(&mut e, take);
        assert_eq!(asked, lk::P0);
        let mut legal = vec![shock];
        if allowed == 2 {
            legal.push(bears);
        }
        assert!(options.len() == legal.len() && legal.iter().all(|id| options.contains(id)));
        if matches!(e.pending(), Pending::ChooseTargets { .. }) {
            lk::aim(&mut e, &[], &[lk::P1]);
        }
        kit::second_main(&mut e);

        let cast = take.then(|| options[0]);
        let mut rest: Vec<_> = top[..6]
            .iter()
            .copied()
            .filter(|id| Some(*id) != cast)
            .collect();
        rest.sort();
        let mut bottom = kit::library(&e, lk::P0)[..rest.len()].to_vec();
        bottom.sort();
        assert_eq!(bottom, rest);
        assert!(bottom.contains(&giant), "too large");
        assert_eq!(lk::top_of(&e, lk::P0, 1), top[6..], "six cards");
        if let Some(cast) = cast {
            assert_ne!(lk::zone_of(&e, cast), Zone::Library);
        }
    }
}

/// "Ward {2}."
#[test]
fn the_cube_has_ward() {
    for paid in [true, false] {
        let mut e = kit::table_now(SEED, &[(&[index::COSMIC_CUBE], &[]), (&[], &[boomerang()])]);
        let cube = lk::obj(&e, lk::P0, index::COSMIC_CUBE);
        lk::next_main(&mut e, lk::P1);
        kit::only_mana(
            &mut e,
            lk::P1,
            &[(ManaColor::Blue, if paid { 4 } else { 2 })],
        );
        cast_with_floating(&mut e, lk::P1, boomerang());
        lk::aim(&mut e, &[cube], &[]);
        assert_eq!(kit::answer_offer(&mut e, paid), (lk::P1, vec![]));
        lk::settle(&mut e);
        let zone = if paid { Zone::Hand } else { Zone::Battlefield };
        assert_eq!(lk::zone_of(&e, cube), zone);
    }
}
