//! `Steam Augury` — `{2}{U}{R}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn steam_augury() -> CardIndex {
    card_index("0aa556a6-66aa-42f1-ba41-0001e10c20a4")
}

/// Oracle: "Reveal the top five cards of your library and separate them into two piles. An opponent chooses one of those piles. Put that pile into your hand and the other into your graveyard."
#[test]
fn steam_augury_separates_top_five_and_moves_opponent_chosen_pile_to_hand() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(
            0,
            &[
                steam_augury(),
                plains(),
                plains(),
                swamp(),
                swamp(),
                forest(),
            ],
        )
        .battlefield(0, &[island(), island(), mountain(), mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let stacked = partials_w1b_kit::replace_library(
        &mut engine,
        p0,
        &[plains(), plains(), swamp(), swamp(), forest()],
    );
    assert_eq!(stacked.len(), 5);
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p0)).len(), 1);

    let hand_cards = vec![stacked[0], stacked[1]];
    let gy_cards = vec![stacked[2], stacked[3], stacked[4]];

    cast_from_hand(&mut engine, p0, steam_augury());
    partials_w1b_kit::drive(&mut engine, stack_is_empty, |_, pending| match pending {
        Pending::ChooseCards {
            player,
            prompt: ChoicePrompt::FirstPile,
            options,
            ..
        } => {
            assert_eq!(*player, p0);
            assert_eq!(options.len(), 5);
            Some(PlayerAction::ChooseObjects {
                objects: hand_cards.clone(),
            })
        }
        Pending::ChoosePile { player, piles, .. } => {
            assert_eq!(*player, p1);
            assert_eq!(piles.len(), 2);
            assert_eq!(piles[0].len(), 2);
            assert_eq!(piles[1].len(), 3);
            Some(PlayerAction::ChooseMode(0))
        }
        Pending::ChooseCards { max: 0, .. } => {
            Some(PlayerAction::ChooseObjects { objects: vec![] })
        }
        _ => None,
    });

    assert_eq!(library_size(&engine, p0), 0);
    for id in hand_cards {
        assert_eq!(partials_w1b_kit::zone_of(&engine, id), Zone::Hand);
    }
    for id in gy_cards {
        assert_eq!(partials_w1b_kit::zone_of(&engine, id), Zone::Graveyard);
    }
    assert!(in_graveyard(&engine, p0, steam_augury()).is_some());
}
