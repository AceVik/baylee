//! `cards/creatures/lgn/voidmage_apprentice.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn voidmage_apprentice() -> CardIndex {
    card_index("980939db-d867-4c16-a288-52f6528f2376")
}

/// Voidmage Apprentice ({1}{U} 1/1 Human Wizard):
/// "Morph {2}{U}{U}"
/// "When this creature is turned face up, counter target spell."
#[test]
fn voidmage_apprentice_morph_counters_target_spell() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[voidmage_apprentice()],
        &[grizzly_bears()],
    );

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, voidmage_apprentice());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);
    let apprentice = lk::obj(&e, lk::P0, voidmage_apprentice());

    reach_their_main_phase(&mut e, lk::P1);
    lk::float(
        &mut e,
        lk::P1,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, lk::P1, grizzly_bears());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0)
    });
    let bears_spell = on_stack(&e, grizzly_bears()).unwrap();

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 2), (ManaColor::Colorless, 2)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: apprentice,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    lk::aim(&mut e, &[bears_spell], &[]);
    lk::settle(&mut e);

    assert_eq!(pt(&e, apprentice), (1, 1));
    assert!(on_battlefield(&e, lk::P1, grizzly_bears()).is_none());
    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());
}
