//! Behavioral tests for Swirling Spriggan.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::color::{Color, ColorSet};

fn swirling_spriggan() -> CardIndex {
    card_index("3b0cea17-9baf-43c7-9f01-44f255e9d687")
}

#[test]
fn swirling_spriggan_changes_your_creatures_colors_until_end_of_turn() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[swirling_spriggan(), llanowar_elves(), forest(), island()],
        )
        .battlefield(1, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elf = on_battlefield(&engine, p0, llanowar_elves()).expect("ally elf on board");
    let opp_ogre = on_battlefield(&engine, p1, gray_ogre()).expect("opp ogre on board");

    let lands: Vec<ObjectId> = all_on_battlefield(&engine, p0, forest())
        .into_iter()
        .chain(all_on_battlefield(&engine, p0, island()))
        .collect();
    for land in lands {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: land })
            .unwrap();
    }
    activate(&mut engine, p0, swirling_spriggan(), 0);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected creature choice");
    };
    assert!(options.contains(&elf));
    assert!(!options.contains(&opp_ogre), "targets only your creatures");
    aim_at(&mut engine, p0, elf);

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCastMode { .. })
    });
    let chosen = ColorSet::from_slice(&[Color::Blue, Color::Red]);
    let slot = choose_cast_kind(&engine, CastModeKind::Colors(chosen));
    engine.apply(p0, PlayerAction::ChooseMode(slot)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().object(elf).unwrap().characteristics().colors,
        chosen
    );

    // Reverts to printed Green at end of turn.
    pass_until(&mut engine, |e| e.state().turn.number >= 2);
    assert_eq!(
        engine.state().object(elf).unwrap().characteristics().colors,
        ColorSet::of(Color::Green)
    );
}
