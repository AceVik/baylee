//! `cards/2005/src/rav/stasis_cell.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn stasis_cell() -> CardIndex {
    card_index("8b2ba6f8-1060-4167-9941-3ab7bd4e0ca8")
}

/// `Stasis Cell` ({4}{U}, Enchantment — Aura):
/// Enchanted creature does not untap during its controller's untap step, and
/// `{3}{U}` attaches it to another target creature (releasing the old one).
#[test]
fn stasis_cell_prevents_untapping_and_reattaches() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[island(), island(), island(), island(), island()])
        .battlefield(1, &[llanowar_elves(), grizzly_bears()])
        .hand(0, &[stasis_cell()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elves = on_battlefield(&engine, p1, llanowar_elves()).unwrap();
    let bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    cast_from_hand(&mut engine, p0, stasis_cell());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![elves],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // P1 taps Elves for mana on P1 Turn 1, then attacks with it? Just tap Elves for mana.
    reach_their_main_phase(&mut engine, p1);
    engine
        .apply(
            p1,
            PlayerAction::ActivateAbility {
                source: elves,
                ability_index: 0,
            },
        )
        .unwrap();
    assert!(is_tapped(&engine, elves));

    // P0 Turn 2 untaps P0's lands; P1 Turn 2 keeps enchanted Elves tapped!
    reach_their_main_phase(&mut engine, p0);
    let islands = all_on_battlefield(&engine, p0, island());
    tap_mana_where(&mut engine, p0, |id| islands[..4].contains(&id));
    activate(&mut engine, p0, stasis_cell(), 2);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bears],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    let cell = on_battlefield(&engine, p0, stasis_cell()).unwrap();
    assert_eq!(aura_kit::attached_to(&engine, cell), Some(bears));

    // Once Stasis Cell moved onto Bears, Elves untaps normally on P1's untap step.
    reach_their_main_phase(&mut engine, p1);
    assert!(!is_tapped(&engine, elves));
}
