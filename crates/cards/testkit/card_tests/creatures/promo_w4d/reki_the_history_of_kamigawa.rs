#[allow(clippy::wildcard_imports)]
use super::*;

fn reki_the_history_of_kamigawa() -> CardIndex {
    card_index("8a7d68ae-ac43-46a6-9dc8-d6b07cc0333c")
}

fn sosuke_son_of_seshiro() -> CardIndex {
    card_index("54856e0f-3264-4f56-a7e0-0160a7b07e3d")
}

#[test]
fn reki_draws_card_on_legendary_spell_cast_and_not_nonlegendary() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                reki_the_history_of_kamigawa(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
            ],
        )
        .hand(0, &[sosuke_son_of_seshiro(), grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let reki = on_battlefield(&engine, p0, reki_the_history_of_kamigawa()).expect("Reki out");
    assert_eq!(pt(&engine, reki), (1, 2));

    let hand_before = hand_size(&engine, p0);
    let lib_before = library_size(&engine, p0);
    cast_from_hand(&mut engine, p0, sosuke_son_of_seshiro());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(library_size(&engine, p0), lib_before - 1);
    assert_eq!(hand_size(&engine, p0), hand_before); // spent 1, drew 1

    cast_from_hand(&mut engine, p0, grizzly_bears());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        library_size(&engine, p0),
        lib_before - 1,
        "nonlegendary spell does not draw"
    );
}
