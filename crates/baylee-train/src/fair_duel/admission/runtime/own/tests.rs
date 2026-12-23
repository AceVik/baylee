use super::super::super::tests::{admitted_fixture, different_table};
use super::super::{Admitted, Opponent};
use super::*;
use crate::features4::SeatKnowledge4;
use crate::features7::inventory::DeckSection7;

fn input(duel: &mut Duel) -> Result<(DeckList, SeatKnowledge4)> {
    let mut received = None;
    duel.initialize_with(|viewer, deck, teams| {
        assert_eq!(teams, [None, None]);
        assert!(deck.name.is_empty());
        for zone in [&deck.main, &deck.sideboard, &deck.commanders] {
            assert!(zone.windows(2).all(|p| p[0].card.get() < p[1].card.get()));
        }
        received = Some((
            deck.clone(),
            SeatKnowledge4::from_deck_list(viewer, teams.len(), deck),
        ));
        Ok(())
    })?;
    received.context("missing initialization")
}

#[test]
fn opponent_and_shuffle_cannot_change_private_initialization() -> Result<()> {
    let opening = |plan: &Admitted, seat| input(&mut plan.duel(0, Opponent::Sharp, seat, 64)?);
    let plan = admitted_fixture()?;
    let first = opening(&plan, 0)?;
    let second = opening(&plan, 1)?;
    let changed = different_table(31, true)?;
    let shuffled = different_table(234, false)?;
    assert_ne!(
        plan.plan().tables[0].decks[1],
        changed.plan().tables[0].decks[1]
    );
    assert_ne!(plan.plan().tables[0].seed, shuffled.plan().tables[0].seed);
    for seat in [0, 1] {
        let seed = plan.duel(0, Opponent::Sharp, seat, 64)?.network_seed;
        assert_eq!(
            seed,
            changed.duel(0, Opponent::Expert, seat, 64)?.network_seed
        );
        assert_eq!(
            seed,
            shuffled.duel(0, Opponent::Sharp, seat, 64)?.network_seed
        );
        assert_ne!(
            seed,
            plan.duel(0, Opponent::Sharp, 1 - seat, 64)?.network_seed
        );
        assert_ne!(seed, plan.duel(1, Opponent::Sharp, seat, 64)?.network_seed);
        assert!(!plan.plan().tables[0].house_seeds.contains(&seed));
    }
    assert_eq!(first, opening(&changed, 0)?);
    assert_ne!(second, opening(&changed, 1)?);
    assert_eq!(first, opening(&shuffled, 0)?);
    assert_eq!(second, opening(&shuffled, 1)?);
    Ok(())
}

#[test]
fn zone_counts_and_opening_life_follow_the_network_seat() -> Result<()> {
    let plan = admitted_fixture()?;
    for (index, main, commanders, life) in [(0, 60, 0, 20), (1, 100, 0, 20), (2, 99, 1, 40)] {
        for seat in [0, 1] {
            let mut duel = plan.duel(index, Opponent::Expert, seat, 64)?;
            let (_, mut knowledge) = input(&mut duel)?;
            let viewer = PlayerId::new(seat);
            assert_eq!(knowledge.viewer, viewer);
            assert!(knowledge.known_cards.is_empty());
            let deck = knowledge
                .inventory
                .registered()
                .context("missing inventory")?;
            assert_eq!(deck.viewer, viewer);
            let count = |section| {
                deck.cards
                    .iter()
                    .filter(|row| row.section == section)
                    .map(|row| row.copies)
                    .sum::<u32>()
            };
            assert_eq!(count(DeckSection7::Library), main);
            assert_eq!(count(DeckSection7::Commander), commanders);
            assert_eq!(
                count(DeckSection7::Sideboard),
                u32::from(index == 0 && seat == 0)
            );
            let view = duel.session.observe_view_with_announcement_context(viewer);
            knowledge.observe_with_announcement_context(&view);
            assert_eq!(&knowledge.starting_life[..2], &[life, life]);
        }
    }
    Ok(())
}

#[test]
fn network_cannot_restart_or_initialize_after_play() -> Result<()> {
    let plan = admitted_fixture()?;
    for case in 0..3 {
        let mut duel = plan.duel(0, Opponent::Sharp, 0, 64)?;
        match case {
            0 => {
                input(&mut duel)?;
            }
            1 => {
                assert!(!duel.step(|_, _| Ok(None))?);
            }
            _ => {
                assert!(
                    duel.initialize_with(|_, _, _| anyhow::bail!("setup failed"))
                        .is_err()
                );
            }
        }
        assert!(duel.initialize_with(|_, _, _| panic!("retry")).is_err());
        assert!(duel.step(|_, _| panic!("invalid host")).is_err());
    }
    Ok(())
}
