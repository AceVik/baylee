//! `Grim Affliction` — `{2}{B}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn grim_affliction() -> CardIndex {
    card_index("411ba1a2-30bb-4618-b874-6be0d996f07d")
}

/// Oracle: "Put a -1/-1 counter on target creature, then proliferate."
#[test]
fn grim_affliction_places_minus_counter_and_can_proliferate_it_and_poison_to_kill_bear() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let virulent_wound = card_index("6a555c10-4dc2-455d-87b4-c7fdbf3d29a6");
    let mut engine = Duel::new(SEED, swamp())
        .hand(0, &[virulent_wound, grim_affliction()])
        .battlefield(0, &[swamp(), swamp(), swamp(), swamp()])
        .battlefield(1, &[index::LLANOWAR_ELVES, index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elves = on_battlefield(&engine, p1, index::LLANOWAR_ELVES).unwrap();
    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();

    // Give P1 1 poison counter via Virulent Wound on 1/1 Llanowar Elves.
    engine
        .apply(
            p0,
            PlayerAction::ActivateManaAbility {
                source: on_battlefield(&engine, p0, swamp()).unwrap(),
            },
        )
        .unwrap();
    cast_with_floating(&mut engine, p0, virulent_wound);
    aim_at(&mut engine, p0, elves);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[1].poison, 1);

    // Cast Grim Affliction targeting 2/2 Grizzly Bears -> places first -1/-1 counter,
    // then proliferates both Grizzly Bears (-1/-1 -> 0/0 dies!) and P1 poison (1 -> 2).
    cast_from_hand(&mut engine, p0, grim_affliction());
    aim_at(&mut engine, p0, bears);
    partials_w1b_kit::drive(&mut engine, stack_is_empty, |_, pending| match pending {
        Pending::ChooseCards {
            prompt: ChoicePrompt::Proliferate,
            options,
            ..
        } => {
            assert!(options.contains(&bears));
            Some(PlayerAction::ChooseObjects {
                objects: vec![bears],
            })
        }
        Pending::YesNo {
            prompt: YesNoPrompt::ProliferatePlayer { player },
            ..
        } => Some(PlayerAction::YesNo(*player == p1)),
        _ => None,
    });

    assert_eq!(
        partials_w1b_kit::zone_of(&engine, bears),
        Zone::Graveyard,
        "2/2 Grizzly Bears took 2 -1/-1 counters total after proliferate and died"
    );
    assert_eq!(engine.state().players[1].poison, 2);
}
