//! The ability Q, Stacking the Deck gives a card in exile ("Exile a card from
//! your hand: Create a copy of this card. You may cast the copy.") at the
//! house's chair, on a real table: the view names the ability on the exiled
//! card, and the house uses it.

// Looks cards up, so this test holds the pool (`baylee-cards-pool`).
use baylee_cards_pool as _;

mod common;

use baylee_ai::HeuristicAgent;
use baylee_core::preset::AIProfile;
use baylee_engine::choice::{Pending, PlayerAction, granted_slot};
use baylee_gamehost::Session;
use common::{ME, table};

/// The house plays Q with mana to spare. Whenever it is offered the ability of
/// the card Q exiled, its view says whose ability that is and which sentence
/// gives it; with the mana for the copy it takes the offer, and the copy comes
/// to be cast.
#[test]
fn the_house_casts_a_copy_of_the_card_q_exiled() {
    let mut board = vec!["Mountain"; 5];
    board.extend(["Plains", "Island", "Swamp", "Forest"].repeat(3));
    let mut session: Session = table(
        (&["Q, Stacking the Deck", "Swamp", "Swamp", "Swamp"], &board),
        (&[], &[]),
    );
    let agent = HeuristicAgent::new(AIProfile::STEADY);
    let (mut offered, mut taken) = (Vec::new(), false);
    for _ in 0..2048 {
        let Some(seat) = session.pending().asked() else {
            break;
        };
        let (pending, view) = session.view_for_with_context(seat).expect("a view");
        let mine = &view.exile[usize::from(ME.get())];
        if let Pending::Priority { player, legal } = &pending
            && *player == ME
        {
            for (source, index) in &legal.abilities {
                let Some(card) = mine.iter().find(|card| card.id == *source) else {
                    continue;
                };
                let slot = granted_slot(*index).expect("an ability it was given");
                let grant = card.grant(slot).expect("the view names it");
                if view.battlefield_of(ME).any(|o| Some(o.id) == grant.source) {
                    assert!(grant.rules.is_some() && grant.text.is_some());
                    offered.push((view.turn, card.name.clone(), view.hand.len()));
                }
            }
        }
        let action = if seat == ME {
            agent.act(&view, &pending)
        } else {
            match &pending {
                Pending::Mulligan { .. } => PlayerAction::MulliganKeep,
                Pending::Priority { .. } => PlayerAction::PassPriority,
                _ => agent.act(&view, &pending),
            }
        };
        if let PlayerAction::ActivateAbility { source, .. } = &action {
            taken |= mine.iter().any(|card| card.id == *source);
        }
        session.act(seat, action).expect("an offered answer");
        if taken && session.pending().asked().is_some() && view.turn > 6 {
            break;
        }
        if view.turn > 12 {
            break;
        }
    }
    offered.dedup();
    assert!(!offered.is_empty(), "the exiled card's ability was offered");
    assert!(taken, "and the house used it: {offered:?}");
}
