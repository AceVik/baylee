//! `cards/instants/mv_2/rapid_decay.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::preset::RULES_REVISION;

fn rapid_decay() -> CardIndex {
    card_index("2c769dfc-79be-4fcb-840c-b72cafdd0a23")
}

/// Rapid Decay cast by player 0 at its target question, with four Forests in
/// player 1's graveyard and two in player 0's.
fn cast(revision: u16) -> (Engine<RegistryLookup>, Vec<ObjectId>, Vec<ObjectId>) {
    let mut e = lk::game_at(revision, SEED, &[], &[], &[rapid_decay()], &[]);
    seed_graveyard(&mut e, lk::P0, 2);
    seed_graveyard(&mut e, lk::P1, 4);
    let of = |e: &Engine<RegistryLookup>, seat| {
        e.state().zones.list(ZoneLocation::Graveyard(seat)).clone()
    };
    let (mine, theirs) = (of(&e, lk::P0), of(&e, lk::P1));
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 2)]);
    cast_with_floating(&mut e, lk::P0, rapid_decay());
    (e, mine, theirs)
}

/// "Exile up to three target cards from a single graveyard." Three of one
/// graveyard go, a fourth is too many, and cards of two graveyards are not a
/// legal choice.
#[test]
fn rapid_decay_exiles_three_cards_of_one_graveyard() {
    let (mut e, mine, theirs) = cast(RULES_REVISION);
    assert_eq!(theirs.len(), 4);
    // The graveyard is named by its owner first.
    lk::aim_player(&mut e, lk::P1);
    let Pending::ChooseTargets {
        options, min, max, ..
    } = e.pending().clone()
    else {
        panic!("a target choice was expected, got {:?}", e.pending());
    };
    assert_eq!((min, max), (0, 3));
    assert!(theirs.iter().all(|c| options.contains(c)));
    assert!(!mine.iter().any(|c| options.contains(c)));
    for refused in [vec![mine[0], theirs[0]], theirs.clone()] {
        assert!(
            e.apply(
                lk::P0,
                PlayerAction::ChooseTargets {
                    objects: refused,
                    players: vec![],
                },
            )
            .is_err()
        );
    }
    lk::aim(&mut e, &theirs[..3], &[]);
    lk::settle(&mut e);
    assert!(
        theirs[..3]
            .iter()
            .all(|c| lk::zone_of(&e, *c) == Zone::Exile)
    );
    assert_eq!(lk::zone_of(&e, theirs[3]), Zone::Graveyard);
    assert!(mine.iter().all(|c| lk::zone_of(&e, *c) == Zone::Graveyard));
}

/// "Cycling {2}", and the one target of the card below revision 6.
#[test]
fn rapid_decay_cycles_for_two() {
    let mut e = lk::game_now(SEED, &[], &[], &[rapid_decay()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 2)]);
    activate(&mut e, lk::P0, rapid_decay(), 0);
    assert!(in_graveyard(&e, lk::P0, rapid_decay()).is_some());
    lk::settle(&mut e);
    assert_eq!(lk::cards_in_hand(&e, lk::P0), 1);
    assert!(in_hand(&e, lk::P0, forest()).is_some());

    let (e, _, _) = cast(5);
    assert!(matches!(e.pending(), Pending::ChooseTargets { max: 1, .. }));
}
