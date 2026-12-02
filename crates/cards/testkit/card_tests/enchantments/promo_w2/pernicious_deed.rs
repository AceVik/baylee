//! `cards/2001/src/apc/pernicious_deed.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn pernicious_deed() -> CardIndex {
    card_index("62e44e0d-eda0-4275-8367-49dab9a087c3")
}

fn mirari_s_wake() -> CardIndex {
    card_index("852657c0-18a4-4b28-b9ae-7728acdb5044")
}

/// `Pernicious Deed` ({1}{B}{G}, Enchantment):
/// `{X}`, Sacrifice: Destroys every artifact, creature, and enchantment with
/// mana value X or less across both players while leaving lands and higher MV
/// permanents intact.
#[test]
fn pernicious_deed_destroys_artifacts_creatures_and_enchantments_up_to_x() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                pernicious_deed(),
                forest(),
                forest(),
                plains(),
                sol_ring(),
                grizzly_bears(),
            ],
        )
        .battlefield(
            1,
            &[
                peace_of_mind(),
                earth_elemental(),
                mirari_s_wake(),
                swamp(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let forests = all_on_battlefield(&engine, p0, forest());
    tap_mana_where(&mut engine, p0, |id| forests.contains(&id));
    activate(&mut engine, p0, pernicious_deed(), 0);
    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, pernicious_deed()).is_some());
    assert!(in_graveyard(&engine, p0, sol_ring()).is_some());
    assert!(in_graveyard(&engine, p0, grizzly_bears()).is_some());
    assert!(in_graveyard(&engine, p1, peace_of_mind()).is_some());

    // Lands (even MV 0) and MV > 2 permanents survive.
    assert!(on_battlefield(&engine, p0, plains()).is_some());
    assert!(on_battlefield(&engine, p1, swamp()).is_some());
    assert!(on_battlefield(&engine, p1, earth_elemental()).is_some());
    assert!(on_battlefield(&engine, p1, mirari_s_wake()).is_some());
}
