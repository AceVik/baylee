//! Metalworker, played: two colorless mana for each artifact card shown.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("9ed9accb-9f0c-40fa-aeea-2d1e1c9d1bd1")
}

/// "{T}: Reveal any number of artifact cards in your hand. Add {C}{C} for
/// each card revealed this way." A mana ability: nothing goes on the stack.
#[test]
fn each_artifact_card_shown_makes_two_mana() {
    for shown in 0..=2 {
        let hand = [sol_ring(), ornithopter(), index::GRIZZLY_BEARS];
        let mut e = kit::game_now(SEED, &[card()], &[], &hand, &[]);
        let worker = kit::obj(&e, P0, card());
        let artifacts = [sol_ring(), ornithopter()].map(|c| in_hand(&e, P0, c).unwrap());
        activate(&mut e, P0, card(), 0);
        let Pending::ChooseCards {
            player,
            options,
            min,
            max,
            ..
        } = e.pending().clone()
        else {
            panic!("which cards are shown is asked, got {:?}", e.pending());
        };
        assert_eq!((player, min, max), (P0, 0, 2));
        assert_eq!(options.len(), 2, "artifact cards only");
        kit::choose(&mut e, &artifacts[..shown]);
        let made = u32::try_from(shown).unwrap() * 2;
        assert_eq!(kit::pool_of(&e, P0, ManaColor::Colorless), made);
        assert_eq!(kit::pool_total(&e, P0), u64::from(made));
        assert!(stack_is_empty(&e));
        assert!(kit::tapped(&e, worker));
        assert_eq!(kit::cards_in_hand(&e, P0), 3, "shown and kept");
    }
}

/// What an earlier activation showed is not counted again.
#[test]
fn a_second_worker_counts_its_own_cards() {
    let mut e = kit::game_now(SEED, &[card(), card()], &[], &[sol_ring()], &[]);
    let ring = in_hand(&e, P0, sol_ring()).unwrap();
    let is_worker = |e: &Engine<RegistryLookup>, id: ObjectId| {
        e.state()
            .object(id)
            .is_some_and(|o| o.card.is_some_and(|c| c.index == card()))
    };
    let board = e.state().zones.list(ZoneLocation::Battlefield).to_vec();
    let workers: Vec<_> = board.into_iter().filter(|&id| is_worker(&e, id)).collect();
    let [first, second] = workers[..] else {
        panic!("two workers, got {workers:?}");
    };
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: first,
            ability_index: 0,
        },
    )
    .unwrap();
    kit::choose(&mut e, &[ring]);
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: second,
            ability_index: 0,
        },
    )
    .unwrap();
    kit::choose(&mut e, &[]);
    assert_eq!(kit::pool_total(&e, P0), 2);
}

/// Below rules revision 6 it is the plain body old games recorded.
#[test]
fn an_old_game_plays_it_as_it_was() {
    assert!(kit::offers_no_ability_at(5, card()));
}
