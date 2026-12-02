//! `cards/2005/src/rav/moldervine_cloak.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn moldervine_cloak() -> CardIndex {
    card_index("dd106f2d-5ede-43f0-928a-1ab392b90854")
}

/// `Moldervine Cloak` ({2}{G}, Enchantment — Aura):
/// Dredge 2 replaces a draw by milling two cards and returning the Aura from
/// graveyard to hand; enchanted creature gets `+3/+3`.
#[test]
fn moldervine_cloak_dredges_back_and_grants_three_three() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                island(),
                island(),
                island(),
                forest(),
                forest(),
                forest(),
                grizzly_bears(),
            ],
        )
        .hand(0, &[moldervine_cloak(), counsel_of_the_soratami()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let cloak = hand_to_graveyard(&mut engine, p0, moldervine_cloak());
    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let lib_before = library_size(&engine, p0);

    // Counsel of the Soratami draws 2 -> Dredge 2 replaces 1st draw (mills 2, returns Cloak), 2nd draws 1.
    let islands = all_on_battlefield(&engine, p0, island());
    tap_mana_where(&mut engine, p0, |id| islands.contains(&id));
    cast_with_floating(&mut engine, p0, counsel_of_the_soratami());
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                player,
                prompt: ChoicePrompt::Dredge,
                ..
            } if *player == p0
        )
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![cloak],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(library_size(&engine, p0), lib_before - 3);
    assert!(in_hand(&engine, p0, moldervine_cloak()).is_some());

    // Cast returned Moldervine Cloak onto Grizzly Bears -> 5/5!
    let forests = all_on_battlefield(&engine, p0, forest());
    tap_mana_where(&mut engine, p0, |id| forests.contains(&id));
    cast_with_floating(&mut engine, p0, moldervine_cloak());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![bears],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, bears), (5, 5));
}
