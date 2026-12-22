//! The Urza's Destiny Seers and their kin: "Reveal any number of [colour]
//! cards in your hand", asked as the ability resolves.

use super::legends_kit as lk;
#[allow(clippy::wildcard_imports)] // the card tests' own vocabulary
use super::*;
use baylee_core::generated::index::HILL_GIANT;

/// Walks to `seat`'s reveal question, checks that it offers exactly `able` and
/// takes none for an answer, and reveals `shown`.
#[track_caller]
pub fn reveal(
    e: &mut Engine<RegistryLookup>,
    seat: PlayerId,
    able: &[ObjectId],
    shown: &[ObjectId],
) {
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseCards { .. }));
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((player, min), (seat, 0), "any number, so none will do");
    assert_eq!(usize::from(max), able.len(), "and every one will do");
    assert!(
        options.len() == able.len() && able.iter().all(|card| options.contains(card)),
        "only the cards of the colour are offered: {options:?}, not {able:?}"
    );
    e.apply(
        seat,
        PlayerAction::ChooseObjects {
            objects: shown.to_vec(),
        },
    )
    .expect("the cards came out of the offer");
    for card in shown {
        assert_eq!(lk::zone_of(e, *card), Zone::Hand, "a revealed card stays");
    }
}

/// Player 0's Seer beside its target, with two cards of its colour, a third
/// one and a card of another colour in hand; the ability is paid with
/// `mana` and aimed. Returns the game at the reveal question and the three
/// cards of the colour.
#[track_caller]
pub fn press(
    seer: CardIndex,
    colour: ManaColor,
    coloured: CardIndex,
    other: CardIndex,
    target: Option<Target>,
) -> (Engine<RegistryLookup>, Vec<ObjectId>) {
    let mut e = lk::game_now(
        SEED,
        &[seer],
        &[HILL_GIANT],
        &[coloured, coloured, coloured, other, forest()],
        &[],
    );
    let able: Vec<ObjectId> = e
        .state()
        .zones
        .list(ZoneLocation::Hand(lk::P0))
        .iter()
        .copied()
        .filter(|id| {
            e.state()
                .object(*id)
                .is_some_and(|o| o.card.is_some_and(|c| c.index == coloured))
        })
        .collect();
    assert_eq!(able.len(), 3);
    let body = lk::obj(&e, lk::P0, seer);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 2)]);
    assert!(
        !lk::offered(&e, seer, lk::P0, 0),
        "the colour is part of it"
    );
    lk::float(&mut e, lk::P0, &[(colour, 1)]);
    activate(&mut e, lk::P0, seer, 0);
    match target {
        Some(Target::Giant) => {
            let giant = lk::obj(&e, lk::P1, HILL_GIANT);
            lk::aim(&mut e, &[giant], &[]);
        }
        Some(Target::Opponent) => lk::aim(&mut e, &[], &[lk::P1]),
        None => {}
    }
    assert!(lk::tapped(&e, body), "{{T}} is part of the cost");
    assert_eq!(lk::pool_total(&e, lk::P0), 0, "and so is all of the mana");
    (e, able)
}

/// What a Seer's ability is aimed at.
#[derive(Clone, Copy)]
pub enum Target {
    /// Player 1's Hill Giant, a 3/3.
    Giant,
    /// Player 1.
    Opponent,
}
