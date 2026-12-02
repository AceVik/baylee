//! `Become Immense` — `{5}{G}` instant with delve.

#[allow(clippy::wildcard_imports)]
use super::*;

fn become_immense() -> CardIndex {
    card_index("40e5b83e-5f53-4b15-8bfd-c0c0b8355a6f")
}

/// Oracle: "Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
/// Target creature gets +6/+6 until end of turn."
#[test]
fn become_immense_delves_five_cards_with_one_forest_and_pumps_six() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[become_immense()])
        .battlefield(0, &[forest(), index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    seed_graveyard(&mut engine, p0, 5);
    let gy = partials_w1b_kit::graveyard_of(&engine, p0);
    assert_eq!(gy.len(), 5);
    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, become_immense());
    partials_w1b_kit::drive(&mut engine, stack_is_empty, |_, pending| match pending {
        Pending::ChooseCards {
            prompt: ChoicePrompt::Delve,
            options,
            max,
            ..
        } => {
            assert_eq!(options.len(), 5);
            assert_eq!(*max, 5);
            Some(PlayerAction::ChooseObjects {
                objects: gy.clone(),
            })
        }
        Pending::ChooseTargets { .. } => Some(PlayerAction::ChooseTargets {
            objects: vec![bears],
            players: vec![],
        }),
        _ => None,
    });

    assert_eq!(pt(&engine, bears), (8, 8));
    for id in gy {
        assert_eq!(partials_w1b_kit::zone_of(&engine, id), Zone::Exile);
    }

    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    assert_eq!(pt(&engine, bears), (2, 2));
}
