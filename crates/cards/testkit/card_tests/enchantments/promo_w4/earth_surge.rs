//! Behavioral test for `cards/enchantments/mv_4/earth_surge.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn earth_surge() -> CardIndex {
    card_index("fb8fae53-3b06-41d8-baa0-638820a4b550")
}

#[test]
fn earth_surge_gives_plus_two_plus_two_only_to_lands_that_are_creatures() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                earth_surge(),
                dryad_arbor(),
                treetop_village(),
                forest(),
                forest(),
                grizzly_bears(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let arbor = on_battlefield(&engine, p0, dryad_arbor()).unwrap();
    let village = on_battlefield(&engine, p0, treetop_village()).unwrap();
    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let plain_forest = on_battlefield(&engine, p0, forest()).unwrap();

    assert_eq!(
        pt(&engine, arbor),
        (3, 3),
        "Dryad Arbor (land creature) gets +2/+2"
    );
    assert_eq!(
        pt(&engine, bears),
        (2, 2),
        "nonland Grizzly Bears gets nothing"
    );
    assert!(
        power_of(&engine, plain_forest).is_none(),
        "ordinary land is not a creature"
    );
    assert!(
        power_of(&engine, village).is_none(),
        "unanimated Treetop Village is not a creature"
    );

    // Animate Treetop Village ({1}{G}) -> 3/3 Ape creature land -> +2/+2 = 5/5.
    let anim = granted_ability_on(&engine, village).expect("Treetop Village animation ability");
    tap_mana_where(&mut engine, p0, |o| o.id != village && o.id != arbor);
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: village,
                ability_index: anim,
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        pt(&engine, village),
        (5, 5),
        "animated Treetop Village gets +2/+2"
    );
}
