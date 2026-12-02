//! `Murderous Cut` — `{4}{B}` instant with delve.

#[allow(clippy::wildcard_imports)]
use super::*;

fn murderous_cut() -> CardIndex {
    card_index("c0ce7d5a-68fd-41f3-b5ba-a1a178cee9ec")
}

/// Oracle: "Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
/// Destroy target creature."
#[test]
fn murderous_cut_delves_four_cards_with_one_swamp_and_destroys_creature() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .hand(0, &[murderous_cut()])
        .battlefield(0, &[swamp()])
        .battlefield(1, &[index::SCATHE_ZOMBIES])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    seed_graveyard(&mut engine, p0, 4);
    let gy = partials_w1b_kit::graveyard_of(&engine, p0);
    let zombie = on_battlefield(&engine, p1, index::SCATHE_ZOMBIES).unwrap();

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, murderous_cut());
    partials_w1b_kit::drive(&mut engine, stack_is_empty, |_, pending| match pending {
        Pending::ChooseTargets { .. } => Some(PlayerAction::ChooseTargets {
            objects: vec![zombie],
            players: vec![],
        }),
        Pending::ChooseCards {
            prompt: ChoicePrompt::Delve,
            options,
            max,
            ..
        } => {
            assert_eq!(options.len(), 4);
            assert_eq!(*max, 4);
            Some(PlayerAction::ChooseObjects {
                objects: gy.clone(),
            })
        }
        _ => None,
    });

    assert!(in_graveyard(&engine, p1, index::SCATHE_ZOMBIES).is_some());
    for id in gy {
        assert_eq!(partials_w1b_kit::zone_of(&engine, id), Zone::Exile);
    }
}
