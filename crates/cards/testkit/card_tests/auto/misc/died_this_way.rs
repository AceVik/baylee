//! "If that creature dies this way, …", played with and without Rest in Peace.
//!
//! A creature that is exiled instead of going to the graveyard was destroyed
//! and did not die (CR 700.4). Below rules revision 6 Kalitas, Bloodchief of
//! Ghet made its token for such a creature too.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use lk::{P0, P1};

/// A duel at `revision` in player 0's main phase with mana for everything.
/// Player 1 has `target`; the third is that creature.
#[track_caller]
fn game(
    revision: u16,
    card: CardIndex,
    target: CardIndex,
    exiles: bool,
) -> (Engine<RegistryLookup>, ObjectId, Zone) {
    let (board, hand): (Vec<CardIndex>, Vec<CardIndex>) =
        if card == index::KALITAS_BLOODCHIEF_OF_GHET {
            (vec![card], vec![])
        } else {
            (vec![], vec![card])
        };
    let mut theirs = vec![target];
    if exiles {
        theirs.push(index::REST_IN_PEACE);
    }
    let mut e = lk::game_at(revision, SEED, &board, &theirs, &hand, &[]);
    lk::float(&mut e, P0, &ManaColor::ALL.map(|color| (color, 5)));
    let target = lk::obj(&e, P1, target);
    let goes_to = if exiles { Zone::Exile } else { Zone::Graveyard };
    (e, target, goes_to)
}

/// "{B}{B}{B}, {T}: Destroy target creature. If that creature dies this way,
/// create a black Vampire creature token. Its power is equal to that creature's
/// power and its toughness is equal to that creature's toughness."
#[test]
fn kalitas_makes_a_vampire_only_of_a_creature_that_died() {
    let kalitas = index::KALITAS_BLOODCHIEF_OF_GHET;
    for (revision, exiles, makes_one) in [
        (5, false, true),
        (6, false, true),
        (5, true, true),
        (6, true, false),
    ] {
        let (mut e, angel, goes_to) = game(revision, kalitas, index::SERRA_ANGEL, exiles);
        lk::use_ability(&mut e, P0, kalitas, 0, &[angel], &[]);
        assert_eq!(lk::zone_of(&e, angel), goes_to);
        let sizes: Vec<_> = tokens_of(&e, P0)
            .into_iter()
            .map(|token| {
                let seen = e.state().object(token).expect("a token").characteristics();
                (seen.power, seen.toughness)
            })
            .collect();
        let expected: &[_] = if makes_one {
            &[(Some(4), Some(4))]
        } else {
            &[]
        };
        assert_eq!(sizes, expected, "at revision {revision}, exiled: {exiles}");
    }
}

/// "Destroy target creature with mana value X. If that creature dies this way,
/// Kaervek's Purge deals damage equal to the creature's power to the creature's
/// controller." and "Destroy target creature. If a white creature dies this
/// way, Cinder Cloud deals damage to that creature's controller equal to the
/// creature's power."
#[test]
fn a_creature_that_was_exiled_instead_costs_its_controller_no_life() {
    for (card, x, target, exiles, life) in [
        (index::KAERVEK_S_PURGE, 5, index::SERRA_ANGEL, false, 16),
        (index::KAERVEK_S_PURGE, 5, index::SERRA_ANGEL, true, 20),
        (index::CINDER_CLOUD, 0, index::SERRA_ANGEL, false, 16),
        (index::CINDER_CLOUD, 0, index::SERRA_ANGEL, true, 20),
        (index::CINDER_CLOUD, 0, index::GRIZZLY_BEARS, false, 20),
    ] {
        for revision in [5, 6] {
            let (mut e, target, goes_to) = game(revision, card, target, exiles);
            lk::announce(&mut e, P0, card, 0, x, &[target], &[]);
            lk::settle(&mut e);
            assert_eq!(lk::zone_of(&e, target), goes_to);
            assert_eq!(lk::life(&e, P1), life, "{card:?}, exiled: {exiles}");
        }
    }
}
