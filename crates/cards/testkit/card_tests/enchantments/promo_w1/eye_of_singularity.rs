//! `cards/1997/src/vis/eye_of_singularity.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn eye_of_singularity() -> CardIndex {
    card_index("e13edf92-cdba-4c24-b81b-088b1554fde6")
}

fn drudge_skeletons() -> CardIndex {
    card_index("c180ed02-07f4-4538-9bea-8c249234a8e2")
}

/// `Eye of Singularity` ({3}{W}, World Enchantment):
/// World rule applies, and on ETB all permanents sharing a name with another
/// permanent are destroyed without regeneration except basic lands.
#[test]
fn eye_of_singularity_etb_destroys_nonbasic_duplicates_ignoring_regeneration() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                plains(),
                swamp(),
                forest(),
                concordant_crossroads(),
                grizzly_bears(),
                drudge_skeletons(),
                ornithopter(),
            ],
        )
        .battlefield(1, &[forest(), grizzly_bears(), drudge_skeletons()])
        .hand(0, &[eye_of_singularity()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Give P0's Drudge Skeletons a regeneration shield before Eye resolves.
    let my_swamp = on_battlefield(&engine, p0, swamp()).unwrap();
    tap_mana_where(&mut engine, p0, |id| id == my_swamp);
    activate(&mut engine, p0, drudge_skeletons(), 0);
    pass_until(&mut engine, stack_is_empty);

    let plains_ids = all_on_battlefield(&engine, p0, plains());
    tap_mana_where(&mut engine, p0, |id| plains_ids.contains(&id));
    cast_with_floating(&mut engine, p0, eye_of_singularity());
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, eye_of_singularity()).is_some());
    assert!(
        in_graveyard(&engine, p0, concordant_crossroads()).is_some(),
        "World rule sent existing World enchantment to graveyard"
    );
    assert!(in_graveyard(&engine, p0, grizzly_bears()).is_some());
    assert!(in_graveyard(&engine, p1, grizzly_bears()).is_some());
    assert!(
        in_graveyard(&engine, p0, drudge_skeletons()).is_some(),
        "\"can't be regenerated\" overrides Drudge Skeletons shield"
    );
    assert!(in_graveyard(&engine, p1, drudge_skeletons()).is_some());
    assert!(
        on_battlefield(&engine, p0, ornithopter()).is_some(),
        "unique nonbasic permanent survives"
    );
    assert!(on_battlefield(&engine, p0, forest()).is_some());
    assert!(on_battlefield(&engine, p1, forest()).is_some());
}

/// When a permanent other than a basic land enters, `Eye of Singularity`
/// destroys all *other* permanents with the same name while keeping the
/// newcomer and ignoring entering basic lands.
#[test]
fn eye_of_singularity_destroys_older_copy_when_newcomer_enters() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[eye_of_singularity(), forest(), ornithopter()])
        .hand(0, &[forest()])
        .hand(1, &[ornithopter()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Playing a second basic Forest triggers nothing against existing basic lands.
    play_land(&mut engine, p0, forest());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(all_on_battlefield(&engine, p0, forest()).len(), 2);

    // P1 casts a new Ornithopter -> old P0 Ornithopter dies, newcomer survives.
    reach_their_main_phase(&mut engine, p1);
    cast_with_floating(&mut engine, p1, ornithopter());
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, ornithopter()).is_some());
    assert!(on_battlefield(&engine, p1, ornithopter()).is_some());
}
