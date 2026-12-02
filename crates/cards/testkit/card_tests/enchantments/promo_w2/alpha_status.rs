//! `cards/2003/src/scg/alpha_status.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn alpha_status() -> CardIndex {
    card_index("839fb071-6585-4f3e-a13e-1c14779b401a")
}

fn fyndhorn_elves() -> CardIndex {
    card_index("df317532-7d36-40fd-938f-e972749c8792")
}

/// `Alpha Status` ({2}{G}, Enchantment — Aura):
/// Enchanted creature gets +2/+2 for each other creature on the battlefield
/// sharing a creature type with it (yours and opponent's), ignoring unmatched
/// types, and updates dynamically when shared creatures leave.
#[test]
fn alpha_status_grants_two_two_per_other_creature_sharing_a_type() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                forest(),
                mountain(),
                llanowar_elves(),
                fyndhorn_elves(),
                grizzly_bears(),
            ],
        )
        .battlefield(1, &[fyndhorn_elves()])
        .hand(0, &[alpha_status(), shock()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_llanowar = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let p0_fyndhorn = on_battlefield(&engine, p0, fyndhorn_elves()).unwrap();

    let forests = all_on_battlefield(&engine, p0, forest());
    tap_mana_where(&mut engine, p0, |id| forests.contains(&id));
    cast_with_floating(&mut engine, p0, alpha_status());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![p0_llanowar],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // 2 other Elves (P0's Fyndhorn + P1's Fyndhorn), Grizzly Bears (Bear) doesn't count -> 1/1 + 4/4 = 5/5.
    assert_eq!(pt(&engine, p0_llanowar), (5, 5));

    // Shock P0's Fyndhorn Elves -> 1 other Elf remains -> shrinks to 3/3.
    let mtn = on_battlefield(&engine, p0, mountain()).unwrap();
    tap_mana_where(&mut engine, p0, |id| id == mtn);
    cast_with_floating(&mut engine, p0, shock());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![p0_fyndhorn],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, p0_llanowar), (3, 3));
}
