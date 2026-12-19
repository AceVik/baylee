//! Vedalken Engineer — {1}{U} — Creature — Vedalken Artificer (1/1)
//! "{T}: Add two mana of any one color. Spend this mana only to cast artifact spells
//!  or activate abilities of artifacts."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn vedalken_engineer() -> CardIndex {
    card_index("b36accb4-cde6-4b1d-b549-8c975cfa999d")
}

fn iron_myr() -> CardIndex {
    card_index("6c5cbab6-ee27-46f5-97a7-df85698d1e9f")
}

fn fountain_of_youth() -> CardIndex {
    card_index("b906923c-9997-4da5-a05e-53eb4d2dff32")
}

fn vedalken_engineer_mana_pays_for_artifact_spells_and_abilities_only_at(revision: u16) {
    let mut e = lk::game_at(
        revision,
        54,
        &[vedalken_engineer(), fountain_of_youth(), shivan_dragon()],
        &[],
        &[iron_myr(), lightning_bolt()],
        &[],
    );
    let dragon = lk::obj(&e, lk::P0, shivan_dragon());
    let fountain = lk::obj(&e, lk::P0, fountain_of_youth());

    activate(&mut e, lk::P0, vedalken_engineer(), 0);
    let Pending::ChooseColor {
        player, options, ..
    } = e.pending().clone()
    else {
        panic!("expected color choice, got {:?}", e.pending());
    };
    assert_eq!(player, lk::P0);
    assert_eq!(options.len(), 5);
    e.apply(lk::P0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();

    assert_eq!(
        e.state().players[0]
            .mana_pool
            .restricted()
            .iter()
            .filter(|m| m.color == ManaColor::Red)
            .map(|m| u32::from(m.amount))
            .sum::<u32>(),
        2
    );
    assert!(!lk::castable(&e, lk::P0, lightning_bolt()));
    let Pending::Priority { legal, .. } = e.pending() else {
        panic!("expected priority");
    };
    assert!(!legal.abilities.iter().any(|&(src, _)| src == dragon));
    assert!(legal.abilities.iter().any(|&(src, _)| src == fountain));
    assert!(lk::castable(&e, lk::P0, iron_myr()));

    cast_with_floating(&mut e, lk::P0, iron_myr());
    lk::settle(&mut e);
    assert!(on_battlefield(&e, lk::P0, iron_myr()).is_some());
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    activate(&mut e, lk::P0, vedalken_engineer(), 0);
    e.apply(lk::P0, PlayerAction::ChooseColor(ManaColor::Blue))
        .unwrap();
    lk::use_ability(&mut e, lk::P0, fountain_of_youth(), 0, &[], &[]);
    assert_eq!(lk::life(&e, lk::P0), 21);
    assert_eq!(lk::pool_total(&e, lk::P0), 0);
}

/// Played at rules revision 3, which changed the card in the regeneration
/// of 17.12.2026, and at 2, which plays its legacy copy
/// (`COMPAT(rules_revision 3)`).
#[test]
fn vedalken_engineer_mana_pays_for_artifact_spells_and_abilities_only() {
    vedalken_engineer_mana_pays_for_artifact_spells_and_abilities_only_at(
        // The legacy copy, below the fix of revision 3.
        2,
    );
    vedalken_engineer_mana_pays_for_artifact_spells_and_abilities_only_at(
        baylee_core::preset::RULES_REVISION,
    );
}
