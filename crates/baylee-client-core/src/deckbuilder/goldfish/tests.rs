use super::{Card, Cost, Goldfish, Land, Link, RUNS, links};
use crate::deckbuilder::{DeckBuilder, PoolCard, SampleSimulation, Zone};
use baylee_core::generated::index::{COUNTERSPELL, FOREST, ISLAND};
use baylee_core::ids::CardIndex;
use baylee_core::mana::ManaCost;

fn card(id: CardIndex) -> PoolCard {
    let def = baylee_cards::by_index(id).unwrap();
    PoolCard::from_registry(&baylee_cards::pool::row_without_partners(def))
}

fn deck(land: CardIndex) -> DeckBuilder {
    let mut deck = DeckBuilder::new();
    deck.set_pool(vec![card(land), card(COUNTERSPELL)], true);
    for slot in [0, 0, 0, 0, 0, 0, 1, 1, 1, 1] {
        assert!(deck.add(slot, Zone::Main));
    }
    deck
}

#[test]
fn histogram_counts_only_the_first_seven_of_each_trial() {
    let deck = deck(ISLAND);
    let mut expected = [0; 8];
    for seed in 0..RUNS {
        let lands = deck
            .sample_hand(u64::from(seed))
            .iter()
            .filter(|&&slot| slot == 0)
            .count();
        expected[lands] += 1;
    }
    let mut simulation = SampleSimulation::default();
    simulation.measure(&deck);
    assert_eq!(simulation.measured, Some(expected));
    let kept = simulation.goldfish.unwrap().kept;
    assert_eq!(kept[0], expected[2] + expected[3] + expected[4]);
}

#[test]
fn wrong_colors_block_counterspell_and_a_different_pool_invalidates_slots() {
    let mut forest = deck(FOREST);
    let island = deck(ISLAND);
    let mut simulation = SampleSimulation::default();
    simulation.measure(&forest);
    let wrong = simulation.goldfish.as_ref().unwrap();
    assert_eq!(wrong.paid, [0; 4]);
    assert_eq!(wrong.blocked[0].slot, 1);
    assert_eq!(wrong.blocked[0].blocked, wrong.blocked[0].attempts);
    assert_eq!(wrong.kept.iter().sum::<u32>(), RUNS);
    assert!(wrong.kept.into_iter().all(|n| n > 0));
    let before = wrong.kept;
    forest.set_pool(island.pool().to_vec(), true);
    assert!(!simulation.valid(&forest));
    simulation.measure(&forest);
    let right = simulation.goldfish.as_ref().unwrap();
    assert_eq!(right.kept, before);
    assert_eq!(right.paid[0], 0);
    assert!(right.paid[1] > 0);
    assert!(right.blocked.is_empty());
    assert_eq!(right.uncertain, 0);
}

#[test]
fn all_lands_force_five_and_a_short_library_does_not_invent_draws() {
    let mut list = DeckBuilder::new();
    list.set_pool(vec![card(ISLAND)], true);
    for _ in 0..9 {
        assert!(list.add(0, Zone::Main));
    }
    let mut simulation = SampleSimulation::default();
    simulation.measure(&list);
    assert!(simulation.goldfish.is_none());
    assert!(list.add(0, Zone::Main));
    simulation.measure(&list);
    let report = simulation.goldfish.as_ref().unwrap();
    assert_eq!(report.kept, [0, 0, RUNS]);
    assert_eq!(report.drops, [RUNS; 4]);
    assert_eq!(report.paid, [0; 4]);
}

#[test]
fn a_tapped_land_becomes_available_next_turn() {
    let cards = [
        Card {
            land: Some(Land {
                colors: 2,
                tapped: true,
            }),
            ..Card::default()
        },
        Card {
            cost: Cost::read(&ManaCost::parse("{U}")),
            ..Card::default()
        },
    ];
    let mut trial = Goldfish::default();
    let mut attempts = [super::Block {
        slot: 0,
        blocked: 0,
        attempts: 0,
    }; 2];
    trial.play(&mut vec![0, 1], &[0, 0, 0], &cards, &mut attempts);
    assert_eq!(trial.paid, [0, 1, 0, 0]);
}

#[test]
fn named_links_require_another_card_in_main_and_are_deduplicated() {
    let deck = deck(ISLAND);
    let mut profiles = links::profiles(&deck);
    let profile = profiles.get_mut(&1).unwrap();
    profile.named_partners = vec![FOREST];
    profile.has_external_named_dependency = true;
    let missing = super::Connections::read(&deck, &profiles);
    assert_eq!(missing.missing, [1]);
    profiles.get_mut(&1).unwrap().named_partners = vec![ISLAND];
    let partner = profiles.get_mut(&0).unwrap();
    partner.named_partners = vec![COUNTERSPELL];
    partner.has_external_named_dependency = true;
    let pair = super::Connections::read(&deck, &profiles);
    assert_eq!(pair.pairs, [(Link::Named, 0, 1)]);
    assert!(pair.missing.is_empty());
}
